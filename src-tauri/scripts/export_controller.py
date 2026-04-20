"""Aura Export Controller — Auto export CapCut/Jianying drafts via UI Automation

Usage:
    python export_controller.py --draft "DraftName" --output "C:/output/video.mp4" --app jianying --resolution 1080P --framerate 30fps --timeout 1200

Outputs JSON status lines to stdout for Tauri to consume.
"""

import sys
import os
import json
import time
import argparse
import shutil
import tempfile
import unicodedata
import subprocess
import asyncio
import gc

def configure_stdio():
    """Force UTF-8 output so draft names with accents don't break JSON logs."""
    for stream_name in ("stdout", "stderr"):
        stream = getattr(sys, stream_name, None)
        if stream and hasattr(stream, "reconfigure"):
            try:
                stream.reconfigure(encoding="utf-8", errors="replace")
            except Exception:
                pass

configure_stdio()

def log_status(status: str, progress: int, **kwargs):
    """Output JSON status line to stdout for Tauri to parse"""
    msg = {"status": status, "progress": progress, **kwargs}
    print(json.dumps(msg, ensure_ascii=False), flush=True)

def check_dependencies():
    """Check if required dependencies are installed"""
    missing = []
    try:
        import uiautomation
    except ImportError:
        missing.append("uiautomation")
    try:
        import pyautogui
    except ImportError:
        missing.append("pyautogui")
    try:
        import winocr
    except ImportError:
        missing.append("winocr")
    if missing:
        log_status("error", 0, message=f"Missing dependencies: {', '.join(missing)}. Install with: pip install {' '.join(missing)}")
        sys.exit(1)

# Only import after check
check_dependencies()
import uiautomation as uia
import pyautogui
import winocr
from PIL import Image
import ctypes
import ctypes.wintypes

# ────────────────────────────────────────────────────────────────────────
# Control Finder helpers
# ────────────────────────────────────────────────────────────────────────

def desc_matcher(target_desc: str, depth: int = 2, exact: bool = False):
    target_desc_lower = target_desc.lower()
    def matcher(control, _depth):
        if _depth != depth:
            return False
        full_desc = control.GetPropertyValue(30159).lower()
        return (target_desc_lower == full_desc) if exact else (target_desc_lower in full_desc)
    return matcher

def class_name_matcher(class_name: str, depth: int = 1, exact: bool = False):
    class_name_lower = class_name.lower()
    def matcher(control, _depth):
        if _depth != depth:
            return False
        curr = control.ClassName.lower()
        return (class_name_lower == curr) if exact else (class_name_lower in curr)
    return matcher

def normalize_search_text(text):
    normalized = unicodedata.normalize("NFKC", str(text or ""))
    return " ".join(normalized.split()).strip().lower()

def strip_accents(text):
    normalized = unicodedata.normalize("NFKD", text)
    return "".join(ch for ch in normalized if not unicodedata.combining(ch))

def _ocr_digit_to_vowel(text):
    """Replace digits that OCR commonly substitutes for Vietnamese accented vowels.
    e.g. 's6i' (OCR of 'sói') → 'soi',  'ph6' (OCR of 'phố') → 'pho'
    Contextual: only replace digits that appear adjacent to letters."""
    result = []
    chars = list(text)
    digit_map = {'6': 'o', '0': 'o', '1': 'i', '3': 'a'}
    for i, ch in enumerate(chars):
        if ch in digit_map:
            # Check if digit is adjacent to a letter (likely accent misread)
            prev_is_alpha = i > 0 and chars[i-1].isalpha()
            next_is_alpha = i < len(chars)-1 and chars[i+1].isalpha()
            if prev_is_alpha or next_is_alpha:
                result.append(digit_map[ch])
                continue
        result.append(ch)
    return "".join(result)

def _make_skeleton(text):
    """Create a consonant skeleton: fix OCR digit misreads, strip accents, and keep letters/digits.
    E.g. 'draft 1' → 'draft 1', 's6i' -> 'soi'
    Keeping digits is CRITICAL to differentiate sequentially numbered drafts!"""
    normalized = normalize_search_text(text)
    fixed = _ocr_digit_to_vowel(normalized)
    stripped = strip_accents(fixed)
    return " ".join("".join(ch for ch in word if ch.isalnum()) for word in stripped.split())

# ────────────────────────────────────────────────────────────────────────
# OCR-based draft finding (for CapCut versions with opaque QML UI)
# ────────────────────────────────────────────────────────────────────────

def _ocr_match_score(target: str, candidate: str) -> int:
    """Score how well an OCR-detected text matches the target draft name.
    Handles OCR misreads of Vietnamese accents (ó→6, à→å, ố→6, etc.).
    
    Scoring strategy:
    100: exact match
     95: accent-stripped exact match  
     90: skeleton match (strips accents+digits+specials, keeps only letters)
     85: word-level skeleton match (same words in same order)
     80: containment (target in candidate or vice versa)
     70: skeleton containment
    """
    target_norm = normalize_search_text(target)
    candidate_norm = normalize_search_text(candidate)
    if not target_norm or not candidate_norm:
        return -1

    # Direct match
    if candidate_norm == target_norm:
        return 100

    # Accent-stripped match
    target_fold = strip_accents(target_norm)
    candidate_fold = strip_accents(candidate_norm)
    if candidate_fold == target_fold:
        return 95

    # Skeleton match: strip accents AND digits AND special chars → keep only letters+spaces
    target_skel = _make_skeleton(target_norm)
    candidate_skel = _make_skeleton(candidate_norm)
    if target_skel and candidate_skel and target_skel == candidate_skel:
        return 90

    # Word-level skeleton match: check if words match after skeleton transform
    target_words = target_skel.split()
    candidate_words = candidate_skel.split()
    if len(target_words) >= 2 and len(candidate_words) >= 2:
        # Same number of words with matching consonant skeletons
        if len(target_words) == len(candidate_words):
            matches = sum(1 for tw, cw in zip(target_words, candidate_words) if tw == cw)
            if matches >= len(target_words) * 0.7:
                return 85

    # Containment matches
    if target_fold in candidate_fold:
        return 80
    if candidate_fold in target_fold:
        return 78

    # Skeleton containment
    if target_skel in candidate_skel:
        return 72
    if candidate_skel in target_skel:
        return 70

    return -1

# Reuse a single event loop for OCR to prevent memory leak
_ocr_event_loop = None
_ocr_call_count = 0

def _run_ocr_on_image(pil_image, lang="en"):
    """Run Windows OCR on a PIL image synchronously. Returns list of {text, words[{text,x,y,w,h}]}.
    Reuses a single event loop to prevent memory leak from creating new loops each call."""
    global _ocr_event_loop, _ocr_call_count
    try:
        if _ocr_event_loop is None or _ocr_event_loop.is_closed():
            _ocr_event_loop = asyncio.new_event_loop()
        result = _ocr_event_loop.run_until_complete(winocr.recognize_pil(pil_image, lang))
        _ocr_call_count += 1
        # Periodic garbage collection every 10 OCR calls to free memory
        if _ocr_call_count % 10 == 0:
            gc.collect()
    except Exception:
        # If loop is broken, recreate it
        try:
            if _ocr_event_loop and not _ocr_event_loop.is_closed():
                _ocr_event_loop.close()
        except Exception:
            pass
        _ocr_event_loop = asyncio.new_event_loop()
        try:
            result = _ocr_event_loop.run_until_complete(winocr.recognize_pil(pil_image, lang))
        except Exception:
            return []
    lines = []
    for line in result.lines:
        words = []
        if hasattr(line, 'words'):
            for w in line.words:
                br = getattr(w, 'bounding_rect', None)
                words.append({
                    "text": w.text,
                    "x": br.x if br else 0,
                    "y": br.y if br else 0,
                    "w": br.width if br else 0,
                    "h": br.height if br else 0,
                })
        lines.append({
            "text": line.text,
            "words": words,
        })
    return lines

def _ocr_screen_region(region=None, scale=0.75):
    """Capture a screen region and run OCR. Returns list of line dicts.
    region = (left, top, width, height) or None for full screen.
    scale: downscale factor (0.75 = ~2x faster OCR).
    Coordinates in returned words are scaled back to original screen size."""
    try:
        screenshot = pyautogui.screenshot(region=region)
        orig_w, orig_h = screenshot.size

        # Downscale for faster OCR
        if scale < 1.0:
            new_w = max(200, int(orig_w * scale))
            new_h = max(100, int(orig_h * scale))
            small = screenshot.resize((new_w, new_h), Image.LANCZOS)
            del screenshot  # Free original immediately
            screenshot = small
            inv_scale = 1.0 / scale
        else:
            inv_scale = 1.0

        rgb = screenshot.convert("RGB")
        del screenshot  # Free screenshot
        ocr_lines = _run_ocr_on_image(rgb)
        del rgb  # Free RGB copy

        # Scale coordinates back to original resolution
        if inv_scale != 1.0:
            for line in ocr_lines:
                for w in line.get("words", []):
                    w["x"] = int(w["x"] * inv_scale)
                    w["y"] = int(w["y"] * inv_scale)
                    w["w"] = int(w["w"] * inv_scale)
                    w["h"] = int(w["h"] * inv_scale)

        return ocr_lines
    except Exception:
        return []

def _ocr_find_text_in_lines(ocr_lines, search_text, offset_x=0, offset_y=0):
    """Find text in OCR results. Returns (found, click_x, click_y, matched_line_text)."""
    search_lower = search_text.lower().strip()
    for line in ocr_lines:
        line_lower = line["text"].lower().strip()
        if search_lower in line_lower or _make_skeleton(search_lower) == _make_skeleton(line_lower):
            if line["words"]:
                words = line["words"]
                cx = offset_x + int((min(w["x"] for w in words) + max(w["x"]+w["w"] for w in words)) / 2)
                cy = offset_y + int((min(w["y"] for w in words) + max(w["y"]+w["h"] for w in words)) / 2)
                return True, cx, cy, line["text"]
    return False, None, None, None

def _ocr_find_label_anchor(ocr_lines, label_text):
    """Find a label line and return its right-edge anchor point."""
    search_lower = label_text.lower().strip()
    search_skeleton = _make_skeleton(search_lower)
    for line in ocr_lines:
        line_lower = line["text"].lower().strip()
        line_skeleton = _make_skeleton(line_lower)
        if search_lower in line_lower or search_skeleton in line_skeleton:
            if line["words"]:
                words = line["words"]
                right_x = int(max(w["x"] + w["w"] for w in words))
                center_y = int((min(w["y"] for w in words) + max(w["y"] + w["h"] for w in words)) / 2)
                return True, right_x, center_y, line["text"]
    return False, None, None, None

def draft_title_matcher(target_name: str, min_depth: int = 1, max_depth: int = 6):
    target_norm = normalize_search_text(target_name)
    target_fold = strip_accents(target_norm)

    def matcher(control, _depth):
        if _depth < min_depth or _depth > max_depth:
            return False
        try:
            full_desc = normalize_search_text(control.GetPropertyValue(30159))
            if "homepagedrafttitle:" not in full_desc:
                return False
            name_part = full_desc.split("homepagedrafttitle:", 1)[1].strip()
            control_name = normalize_search_text(getattr(control, "Name", ""))
            name_fold = strip_accents(name_part)
            control_name_fold = strip_accents(control_name)

            exact_candidates = [name_part, control_name]
            fold_candidates = [name_fold, control_name_fold]

            if any(candidate and (candidate == target_norm or target_norm in candidate or candidate in target_norm) for candidate in exact_candidates):
                return True
            if any(candidate and (candidate == target_fold or target_fold in candidate or candidate in target_fold) for candidate in fold_candidates):
                return True
        except Exception:
            return False
        return False

    return matcher

def extract_draft_title(control):
    try:
        full_desc = normalize_search_text(control.GetPropertyValue(30159))
    except Exception:
        full_desc = ""
    if "homepagedrafttitle:" in full_desc:
        return full_desc.split("homepagedrafttitle:", 1)[1].strip()

    try:
        name = normalize_search_text(getattr(control, "Name", ""))
    except Exception:
        name = ""
    if name:
        return name
    return ""

def draft_match_score(target_name: str, candidate_name: str):
    target_norm = normalize_search_text(target_name)
    candidate_norm = normalize_search_text(candidate_name)
    if not target_norm or not candidate_norm:
        return -1

    target_fold = strip_accents(target_norm)
    candidate_fold = strip_accents(candidate_norm)

    if candidate_norm == target_norm:
        return 100
    if candidate_fold == target_fold:
        return 95
    if target_norm in candidate_norm:
        return 80
    if target_fold in candidate_fold:
        return 75
    if candidate_norm in target_norm:
        return 70
    if candidate_fold in target_fold:
        return 65
    return -1

def unique_titles(items, limit=12):
    seen = []
    for item in items:
        if item and item not in seen:
            seen.append(item)
        if len(seen) >= limit:
            break
    return seen

def text_or_desc_contains(control, keywords):
    try:
        name = normalize_search_text(getattr(control, "Name", ""))
    except Exception:
        name = ""
    try:
        desc = normalize_search_text(control.GetPropertyValue(30159))
    except Exception:
        desc = ""
    haystacks = [name, desc]
    for keyword in keywords:
        folded = strip_accents(normalize_search_text(keyword))
        for text in haystacks:
            if folded and folded in strip_accents(text):
                return True
    return False

# ────────────────────────────────────────────────────────────────────────
# ExportController — supports both Jianying and CapCut
# ────────────────────────────────────────────────────────────────────────

# Window names for both apps
WINDOW_CONFIGS = {
    "jianying": {
        "window_name": "剪映专业版",
        "home_class": "homepage",
        "main_class": "mainwindow",
        "export_window_name": "导出",
    },
    "capcut": {
        "window_name": "CapCut",
        "home_class": "homepage",
        "main_class": "mainwindow",
        "export_window_name": "Export",
    },
}

# Path to persist UI cache between Python process invocations
# (Rust spawns a new Python process for each draft in batch export)
_UI_CACHE_FILE = os.path.join(tempfile.gettempdir(), "capcut_ui_cache.json")

class ExportController:
    _RESOLUTION_VALUES = {"480p", "720p", "1080p", "2k", "4k", "8k"}
    def __init__(self, app_type="jianying"):
        self.config = WINDOW_CONFIGS.get(app_type, WINDOW_CONFIGS["jianying"])
        self.app = None
        self.app_status = "unknown"
        self.app_sub_status = "none"
        # UI position cache — learned from first OCR pass, reused for all drafts
        self._ui_cache = {}
        self._load_ui_cache()
        self.get_window(prefer="home")

    def _load_ui_cache(self):
        """Load cached UI positions from disk (persisted from previous draft export)."""
        try:
            if os.path.exists(_UI_CACHE_FILE):
                with open(_UI_CACHE_FILE, "r") as f:
                    data = json.load(f)
                # Only use cache if recent (< 30 minutes) to handle resolution changes
                if time.time() - data.get("_timestamp", 0) < 1800:
                    if data.get("_export_layout_version") != getattr(self, "_EXPORT_LAYOUT_VERSION", 1):
                        self._ui_cache = {}
                        return
                    self._ui_cache = data
                    keys = [k for k in self._ui_cache if not k.startswith("_")]
                    log_status("configuring", 35, message=f"Loaded cached UI layout ({len(keys)} positions)")
                    return
        except Exception:
            pass
        self._ui_cache = {}

    def _save_ui_cache(self):
        """Persist UI cache to disk for next draft in batch export."""
        try:
            self._ui_cache["_timestamp"] = time.time()
            with open(_UI_CACHE_FILE, "w") as f:
                json.dump(self._ui_cache, f)
        except Exception:
            pass

    def _classify_window(self, control):
        try:
            if control.Name != self.config["window_name"]:
                return None
            class_name = control.ClassName.lower()
        except Exception:
            return None
        if self.config["home_class"] in class_name:
            return "home"
        if self.config["main_class"] in class_name:
            return "edit"
            
        # Fallback for modern CapCut generic Window/QML classes
        if class_name == "window" or "window" in class_name or "qmltype" in class_name:
            if "homepage" in class_name or "home" in class_name:
                return "home"
            if "mainwindow" in class_name:
                return "edit"
                
            # Unknown or generic class — use OCR on the top navigation bar to distinguish
            # This is much more robust than UIA node hunting which fails silently.
            try:
                rect = control.BoundingRectangle
                region = (int(rect.left), int(rect.top), int(rect.right - rect.left), min(150, int(rect.bottom - rect.top)))
                ocr_lines = _ocr_screen_region(region)
                top_text = " ".join(l["text"].lower() for l in ocr_lines)
                
                # Edit screen has top navigation and media tools
                edit_keywords = ["export", "menu", "media", "audio", "text", "stickers", "effects", "transitions"]
                if any(kw in top_text for kw in edit_keywords):
                    return "edit"
                
                # Home screen has project creation UI
                home_keywords = ["create project", "projects", "video studio", "record screen", "join pro"]
                if any(kw in top_text for kw in home_keywords):
                    return "home"
            except Exception:
                pass
                
            # Default to edit if we can't tell, because assuming home when in edit
            # causes dangerous misclicks on the timeline.
            return "edit"

    def _list_app_windows(self):
        windows = []
        try:
            root = uia.GetRootControl()
            children = root.GetChildren()
        except Exception:
            return windows
        for control in children:
            status = self._classify_window(control)
            if status:
                windows.append((status, control))
        return windows

    def _find_export_window(self, window):
        # Strategy 1: UIA child window search
        try:
            export_win = window.WindowControl(searchDepth=1, Name=self.config["export_window_name"])
            if export_win and export_win.Exists(0):
                return export_win
        except Exception:
            pass
        # Strategy 2: Search ALL top-level windows (export dialog may be separate)
        try:
            root = uia.GetRootControl()
            for child in root.GetChildren():
                try:
                    if child.Name == self.config["export_window_name"]:
                        return child
                except Exception:
                    continue
        except Exception:
            pass
        return None

    def _apply_window(self, window, status):
        try:
            if self.app and self.app.Exists(0):
                try: self.app.SetTopmost(False)
                except Exception: pass
        except Exception:
            pass
        self.app = window
        self.app_status = status
        self._init_sub_status()
        try: self.app.SetActive()
        except Exception: pass

    def get_window(self, prefer=None):
        """Find the app window and set status, supporting separate Home/Edit windows."""
        windows = self._list_app_windows()
        if not windows:
            raise RuntimeError(f"Window '{self.config['window_name']}' not found. Make sure the app is open.")

        if prefer == "pre_export":
            for status, window in windows:
                if status != "edit":
                    continue
                export_win = self._find_export_window(window)
                if export_win is not None:
                    self._apply_window(export_win, "pre_export")
                    return
            raise RuntimeError("Export window not found")

        if prefer in ("home", "edit"):
            for status, window in windows:
                if status == prefer:
                    export_win = self._find_export_window(window)
                    if export_win is not None:
                        self._apply_window(export_win, "pre_export")
                    else:
                        self._apply_window(window, status)
                    return

        # Default preference: export popup > edit > home
        for status, window in windows:
            if status == "edit":
                export_win = self._find_export_window(window)
                if export_win is not None:
                    self._apply_window(export_win, "pre_export")
                    return
        for wanted in ("edit", "home"):
            for status, window in windows:
                if status == wanted:
                    self._apply_window(window, status)
                    return

    def _wait_for_status(self, expected_status, max_checks=8, interval=1.0):
        for _ in range(max_checks):
            try:
                self.get_window(prefer=expected_status)
                if self.app_status == expected_status:
                    return True
            except Exception:
                pass
            time.sleep(interval)
        return False

    def _init_sub_status(self):
        if self.app_status == "pre_export":
            self.app_sub_status = "exporting"
            # Try UIA first
            try:
                ok_btn = self.app.TextControl(searchDepth=2, Compare=desc_matcher("ExportOkBtn", exact=True))
                if ok_btn.Exists(0):
                    self.app_sub_status = "export_start"
                    return
                close_btn = self.app.TextControl(searchDepth=2, Compare=desc_matcher("ExportSucceedCloseBtn"))
                if close_btn.Exists(0):
                    self.app_sub_status = "export_succeed"
                    return
            except Exception:
                pass
            # OCR fallback for sub-status detection
            try:
                rect = self.app.BoundingRectangle
                region = (int(rect.left), int(rect.top), int(rect.right - rect.left), int(rect.bottom - rect.top))
                ocr_lines = _ocr_screen_region(region)
                all_text = " ".join(l["text"].lower() for l in ocr_lines)
                # Check for share/publish dialog FIRST (has TikTok/YouTube, "video is saved")
                share_indicators = ["video is saved", "share it now", "tiktok", "youtube"]
                if any(kw in all_text for kw in share_indicators):
                    self.app_sub_status = "export_succeed"
                elif "successfully" in all_text or "success" in all_text or "close" in all_text:
                    self.app_sub_status = "export_succeed"
                elif "resolution" in all_text or "frame rate" in all_text or "quality" in all_text:
                    self.app_sub_status = "export_start"
                # else stays as "exporting"
            except Exception:
                pass
        else:
            self.app_sub_status = "none"

    def _ensure_focus(self):
        """Try to bring CapCut to foreground. Best-effort only.
        For critical keystrokes, use _post_hotkey() instead which bypasses focus."""
        user32 = ctypes.windll.user32
        hwnd = self._find_capcut_hwnd()
        if not hwnd:
            try: self.app.SetActive()
            except: pass
            time.sleep(0.3)
            return
        # Restore if minimized
        if user32.IsIconic(hwnd):
            user32.ShowWindow(hwnd, 9)
            time.sleep(0.3)
        # Alt trick + SetForegroundWindow
        user32.keybd_event(0x12, 0, 0, 0)
        user32.keybd_event(0x12, 0, 2, 0)
        user32.SetForegroundWindow(hwnd)
        time.sleep(0.3)

    def _find_capcut_hwnd(self):
        """Find the CapCut window HWND by title. Returns int or None."""
        user32 = ctypes.windll.user32
        hwnd = user32.FindWindowW(None, self.config["window_name"])
        if hwnd:
            return hwnd
        # Fallback: try self.app handle
        try:
            h = self.app.NativeWindowHandle
            if h:
                return h
        except Exception:
            pass
        return None

    def _post_hotkey(self, *keys):
        """Send a keyboard shortcut to CapCut's window.

        HYBRID approach for Qt/QML apps:
        - Modifiers (Ctrl/Alt/Shift): use keybd_event (updates GLOBAL keyboard state)
        - Main key: use PostMessage (targets specific HWND, bypasses focus)

        Why: Qt calls GetKeyState() to check modifiers. PostMessage alone does NOT
        update the key state table, so Qt sees "W" not "Ctrl+W".
        keybd_event DOES update key state, so Qt correctly sees Ctrl is held.

        Usage:
            _post_hotkey("ctrl", "w")           -> Ctrl+W
            _post_hotkey("ctrl", "alt", "q")    -> Ctrl+Alt+Q
            _post_hotkey("escape")              -> Escape (no modifier)
        """
        WM_KEYDOWN = 0x0100
        WM_KEYUP   = 0x0101
        KEYEVENTF_KEYUP = 0x0002

        MODIFIER_VK = {
            "ctrl": 0x11, "control": 0x11,
            "alt": 0x12, "menu": 0x12,
            "shift": 0x10,
        }
        VK_MAP = {
            "enter": 0x0D, "return": 0x0D,
            "escape": 0x1B, "esc": 0x1B,
            "tab": 0x09, "space": 0x20,
        }
        SCAN_MAP = {
            0x11: 0x1D, 0x12: 0x38, 0x10: 0x2A,
            0x0D: 0x1C, 0x1B: 0x01, 0x09: 0x0F,
        }

        user32 = ctypes.windll.user32
        hwnd = self._find_capcut_hwnd()
        if not hwnd:
            log_status("finishing", 97, message="WARNING: No CapCut window found!")
            return False

        # Separate modifiers from main keys
        modifiers = []  # Will use keybd_event (global state)
        main_keys = []  # Will use PostMessage (targeted)

        for key in keys:
            kl = key.lower()
            if kl in MODIFIER_VK:
                modifiers.append(MODIFIER_VK[kl])
            elif kl in VK_MAP:
                main_keys.append(VK_MAP[kl])
            elif len(kl) == 1:
                main_keys.append(ord(kl.upper()))
            else:
                log_status("finishing", 97, message=f"WARNING: Unknown key '{key}'")
                return False

        def get_scan(vk):
            if vk in SCAN_MAP:
                return SCAN_MAP[vk]
            return user32.MapVirtualKeyW(vk, 0) or 0

        def make_lparam_down(sc):
            return 1 | (sc << 16)

        def make_lparam_up(sc):
            return 1 | (sc << 16) | (1 << 30) | (1 << 31)

        # Step 1: Press modifiers via keybd_event (updates GLOBAL key state)
        for vk in modifiers:
            sc = get_scan(vk)
            user32.keybd_event(vk, sc, 0, 0)
            time.sleep(0.02)

        # Step 2: Send main key via PostMessage (targeted to CapCut HWND)
        for vk in main_keys:
            sc = get_scan(vk)
            user32.PostMessageW(hwnd, WM_KEYDOWN, vk, make_lparam_down(sc))
            time.sleep(0.02)

        # Step 3: Release main key via PostMessage
        for vk in reversed(main_keys):
            sc = get_scan(vk)
            user32.PostMessageW(hwnd, WM_KEYUP, vk, make_lparam_up(sc))
            time.sleep(0.02)

        # Step 4: Release modifiers via keybd_event
        for vk in reversed(modifiers):
            sc = get_scan(vk)
            user32.keybd_event(vk, sc, KEYEVENTF_KEYUP, 0)
            time.sleep(0.02)

        return True

    def _wait_for_export_window(self, max_checks=8, interval=1.0):
        return self._wait_for_status("pre_export", max_checks=max_checks, interval=interval)

    def _detect_export_dialog_via_ocr(self):
        """Check if the export settings dialog is visible on screen using OCR."""
        try:
            region = self._get_export_dialog_region()
            if not region:
                return False
            ocr_lines = _ocr_screen_region(region, scale=0.95)
            all_text = " ".join(l["text"].lower() for l in ocr_lines)
            if (
                ("resolution" in all_text or "frame rate" in all_text or "codec" in all_text)
                and ("export" in all_text or "cancel" in all_text or "export to" in all_text)
            ):
                return True
        except Exception:
            pass
        return False

    def _try_open_export_shortcut(self):
        """Try Ctrl+E once as a fallback. This CapCut build often ignores it."""
        self._ensure_focus()
        log_status("clicking_export", 30, message="Pressing Ctrl+E...")
        try:
            pyautogui.hotkey("ctrl", "e")
        except Exception:
            return False
        for _ in range(3):
            time.sleep(0.7)
            if self._wait_for_export_window(max_checks=1, interval=0.2):
                log_status("clicking_export", 30, message="Export dialog opened via Ctrl+E")
                return True
            if self._detect_export_dialog_via_ocr():
                try:
                    self.get_window(prefer="pre_export")
                except Exception:
                    self.app_status = "pre_export"
                    self.app_sub_status = "export_start"
                log_status("clicking_export", 30, message="Export dialog opened via Ctrl+E (OCR)")
                return True
        log_status("clicking_export", 30, message="Ctrl+E did not open dialog")
        return False

    def _get_edit_toolbar_region(self):
        try:
            rect = self.app.BoundingRectangle
            width = int(rect.right - rect.left)
            height = int(rect.bottom - rect.top)
            return (
                int(rect.left + width * 0.62),
                int(rect.top),
                int(width * 0.36),
                min(140, int(height * 0.14)),
            )
        except Exception:
            return None

    def _click_open_export_button(self):
        """Open the export dialog from the edit toolbar, preferring cached/OCR button clicks."""
        cache_key = "open_export_button"
        if cache_key in self._ui_cache:
            try:
                cx, cy = self._ui_cache[cache_key]
                log_status("clicking_export", 30, message=f"Clicking cached Export button at ({cx},{cy})")
                pyautogui.click(cx, cy)
                time.sleep(0.9)
                if self._detect_export_dialog_via_ocr() or self._wait_for_export_window(max_checks=1, interval=0.2):
                    try:
                        self.get_window(prefer="pre_export")
                    except Exception:
                        self.app_status = "pre_export"
                        self.app_sub_status = "export_start"
                    return True
                log_status("clicking_export", 30, message="Cached Export button missed, dropping cache")
                self._ui_cache.pop(cache_key, None)
                self._save_ui_cache()
            except Exception:
                pass

        region = self._get_edit_toolbar_region()
        if not region:
            return False
        try:
            ocr_lines = _ocr_screen_region(region, scale=1.0)
            found, cx, cy, matched = _ocr_find_text_in_lines(ocr_lines, "Export", region[0], region[1])
            if not found:
                found, cx, cy, matched = _ocr_find_text_in_lines(ocr_lines, "Post", region[0], region[1])

            if found:
                log_status("clicking_export", 30, message=f"Clicking toolbar {matched} at ({cx},{cy})")
                self._ui_cache[cache_key] = [cx, cy]
                self._save_ui_cache()
                pyautogui.click(cx, cy)
                time.sleep(0.9)
                if self._detect_export_dialog_via_ocr() or self._wait_for_export_window(max_checks=1, interval=0.2):
                    try:
                        self.get_window(prefer="pre_export")
                    except Exception:
                        self.app_status = "pre_export"
                        self.app_sub_status = "export_start"
                    return True
                log_status("clicking_export", 30, message="Toolbar OCR clicked Export but dialog did not appear")
        except Exception:
            pass
        return False

    def _wait_for_project_loaded(self, timeout=90):
        """Wait for CapCut to finish loading the project by probing the Export shortcut (Ctrl+E)
        and checking UIA. This uses zero OCR and zero CPU!"""
        log_status("loading_project", 20, message="Waiting for project to load (fast shortcut probing)...")
        start = time.time()
        time.sleep(4)  # Initial settle time
        
        while time.time() - start < timeout:
            self._ensure_focus()
            try:
                # If CapCut is not fully loaded, it will ignore Ctrl+E. 
                # If it is loaded, the Export dialog will pop up!
                pyautogui.hotkey("ctrl", "e")
            except Exception:
                pass
            
            # Wait 0.5s to see if Export window came up
            if self._wait_for_export_window(max_checks=2, interval=0.5) or self._detect_export_dialog_via_ocr():
                log_status("loading_project", 25, message="Project loaded! Export dialog opened via Ctrl+E skip.")
                # Auto-transition to pre_export since dialog is ready
                self.app_status = "pre_export"
                self.app_sub_status = "export_start"
                return True
                
            elapsed = int(time.time() - start)
            log_status("loading_project", 22, message=f"Loading... {elapsed}s (Probing Ctrl+E)")
            time.sleep(2.5)  # Wait before trying again
            
        log_status("loading_project", 25, message=f"Project load timed out after {timeout}s")
        return False

    def _iter_descendants(self, control, depth=0, max_depth=14):
        if control is None or depth >= max_depth:
            return
        try:
            children = control.GetChildren()
        except Exception:
            return
        for child in children:
            yield child
            yield from self._iter_descendants(child, depth + 1, max_depth)

    def _find_draft_control_fallback(self, draft_name: str):
        best_control = None
        best_score = -1
        seen_titles = []

        for control in self._iter_descendants(self.app, max_depth=14):
            title = extract_draft_title(control)
            if not title:
                continue
            score = draft_match_score(draft_name, title)
            if title not in seen_titles:
                seen_titles.append(title)
            if score > best_score:
                best_score = score
                best_control = control

        if best_score >= 65:
            return best_control, seen_titles[:10]
        return None, seen_titles[:10]

    def _capture_debug_screenshot(self, tag: str):
        try:
            debug_dir = os.path.join(tempfile.gettempdir(), "capcutsync-export-debug")
            os.makedirs(debug_dir, exist_ok=True)
            filename = f"{tag}_{int(time.time())}.png"
            path = os.path.join(debug_dir, filename)
            pyautogui.screenshot(path)
            return path
        except Exception:
            return ""

    def _get_draft_list_layout(self):
        rect = self.app.BoundingRectangle
        left = int(rect.left)
        top = int(rect.top)
        width = int(rect.right - rect.left)
        height = int(rect.bottom - rect.top)

        # Modern CapCut keeps the Projects table in the lower half of the home window.
        # Scroll only inside that area to avoid hitting banners/AI tools above.
        content_left = left + max(300, int(width * 0.16))
        content_top = top + max(640, int(height * 0.63))
        content_right = int(rect.right) - max(28, int(width * 0.02))
        content_bottom = int(rect.bottom) - max(70, int(height * 0.07))
        row_step = max(58, int(height * 0.055))
        return {
            "left": content_left,
            "top": content_top,
            "right": content_right,
            "bottom": content_bottom,
            "row_step": row_step,
            "width": max(1, content_right - content_left),
            "height": max(1, content_bottom - content_top),
        }

    def _get_project_area_layout(self):
        """Get the broader project area including the Name column headers for OCR."""
        rect = self.app.BoundingRectangle
        left = int(rect.left)
        top = int(rect.top)
        width = int(rect.right - rect.left)
        height = int(rect.bottom - rect.top)

        # Project area: from sidebar end to ~60% width (Name column), from Projects header to bottom
        area_left = left + max(220, int(width * 0.12))
        area_top = top + max(460, int(height * 0.45))
        area_right = left + max(900, int(width * 0.47))
        area_bottom = int(rect.bottom) - max(30, int(height * 0.03))
        return {
            "left": area_left,
            "top": area_top,
            "right": area_right,
            "bottom": area_bottom,
            "width": max(1, area_right - area_left),
            "height": max(1, area_bottom - area_top),
        }

    def _find_draft_via_ocr(self, draft_name: str):
        """Find a draft by taking a screenshot of the project list and running OCR.
        Returns (click_x, click_y, matched_text, all_titles) or (None, None, None, all_titles)."""
        try:
            area = self._get_project_area_layout()
            screenshot = pyautogui.screenshot(
                region=(area["left"], area["top"], area["width"], area["height"])
            )
            pil_img = screenshot.convert("RGB")
        except Exception as e:
            log_status("retrying", 15, message=f"OCR screenshot failed: {e}")
            return None, None, None, []

        ocr_lines = _run_ocr_on_image(pil_img, lang="en")
        if not ocr_lines:
            return None, None, None, []

        # Filter out UI labels (Projects, Name, Size, Duration, etc.)
        ui_labels = {"projects", "name", "size", "duration", "last edited", "all",
                     "trash", "project sync", "search", "create project",
                     "long video to", "shorts", "al video", "al image",
                     "video translator", "ai dialogue scene", "ai fashion model",
                     "text to speech", "enhance quality", "auto cutout",
                     "more tools", "video studio", "record screen"}

        best_score = -1
        best_click_x = None
        best_click_y = None
        best_text = None
        all_titles = []

        for line in ocr_lines:
            line_text = line["text"].strip()
            line_lower = line_text.lower()

            # Skip known UI labels
            if line_lower in ui_labels:
                continue
            # Skip very short text (likely partial UI)
            if len(line_text) < 3:
                continue

            all_titles.append(line_text)
            score = _ocr_match_score(draft_name, line_text)

            if score > best_score:
                best_score = score
                best_text = line_text
                # Calculate click position: center of the line's words
                if line["words"]:
                    words = line["words"]
                    min_x = min(w["x"] for w in words)
                    max_x = max(w["x"] + w["w"] for w in words)
                    min_y = min(w["y"] for w in words)
                    max_y = max(w["y"] + w["h"] for w in words)
                    # Convert from crop-relative to screen-absolute coordinates
                    best_click_x = area["left"] + int((min_x + max_x) / 2)
                    best_click_y = area["top"] + int((min_y + max_y) / 2)

        if best_score >= 65 and best_click_x is not None:
            return best_click_x, best_click_y, best_text, all_titles
        return None, None, None, all_titles

    def _click_draft_at_position(self, x: int, y: int, draft_name: str):
        """Single-click at the given screen coordinates to open a draft."""
        log_status("retrying", 15, message=f"OCR found '{draft_name}', clicking at ({x}, {y})")
        # CapCut only needs a single click. Aggressive double clicks can crash or open 2 instances!
        pyautogui.click(x, y)
        if not self._wait_for_status("edit", max_checks=10, interval=1.0):
            log_status("retrying", 15, message="Did not enter edit mode, retrying click...")
            pyautogui.click(x, y)
            self._wait_for_status("edit", max_checks=8, interval=1.0)

    def _visible_draft_titles(self, limit=12):
        # First try UIA-based titles
        titles = []
        for control in self._iter_descendants(self.app, max_depth=14):
            title = extract_draft_title(control)
            if title:
                titles.append(title)
        result = unique_titles(titles, limit=limit)

        # If UIA found nothing (opaque QML), fall back to OCR
        if not result:
            _, _, _, ocr_titles = self._find_draft_via_ocr("")
            result = unique_titles(ocr_titles, limit=limit)

        return result

    def _scroll_draft_list(self, pages=1):
        layout = self._get_draft_list_layout()
        center_x = int((layout["left"] + layout["right"]) / 2)
        center_y = int((layout["top"] + layout["bottom"]) / 2)
        pyautogui.moveTo(center_x, center_y)
        for _ in range(max(0, pages)):
            pyautogui.scroll(-900)
            time.sleep(0.4)

    def _click_draft_control(self, control):
        click_target = None
        try:
            click_target = control.GetParentControl()
        except Exception:
            click_target = None
        if click_target is None:
            click_target = control

        click_target.Click(simulateMove=False)
        if not self._wait_for_status("edit", max_checks=10, interval=1.0):
            try:
                log_status("retrying", 15, message="Did not enter edit mode, retrying UIA click...")
                click_target.Click(simulateMove=False)
            except Exception:
                pass
            self._wait_for_status("edit", max_checks=8, interval=1.0)

    def _click_draft_rank_fallback(self, draft_rank: int):
        raise RuntimeError("Draft rank fallback is disabled to avoid blind clicks")

    def _find_project_search_control(self):
        search_keywords = ["search", "搜索"]
        for control in self._iter_descendants(self.app, max_depth=8):
            try:
                control_type = str(getattr(control, "ControlTypeName", ""))
            except Exception:
                control_type = ""
            if "button" not in control_type.lower() and "edit" not in control_type.lower():
                continue
            if text_or_desc_contains(control, search_keywords):
                return control
        return None

    def _focus_project_search(self):
        search_control = self._find_project_search_control()
        if search_control is not None:
            try:
                log_status("retrying", 15, message="Trying project search control")
                search_control.Click(simulateMove=False)
                time.sleep(0.8)
                return True
            except Exception:
                return False
        return False

    def _open_draft_via_search(self, draft_name: str):
        log_status("retrying", 15, message=f"Search fallback disabled for '{draft_name}' to avoid blind clicks")
        return False

    def _get_process_path(self, pid):
        try:
            cmd = ['powershell', '-Command', f"(Get-Process -Id {pid} | Select-Object -First 1).Path"]
            return subprocess.check_output(cmd, creationflags=0x08000000).decode().strip()
        except Exception:
            return ""

    def _force_restart_app(self):
        log_status("retrying", 15, message="Draft not found! Forcing CapCut restart to clear RAM cache...")
        try:
            pid = self.app.ProcessId
            path = self._get_process_path(pid)
            
            # Kill process
            subprocess.call(['taskkill', '/F', '/PID', str(pid), '/T'], creationflags=0x08000000)
            time.sleep(2)
            self.app = None
            self.app_status = "unknown"
            self.app_sub_status = "none"
            
            if not path or not os.path.exists(path):
                # Try finding any CapCut process earlier
                try:
                    cmd = ['powershell', '-Command', "(Get-Process CapCut | Select-Object -First 1).Path"]
                    path = subprocess.check_output(cmd, creationflags=0x08000000).decode().strip()
                except: pass
                
            if not path or not os.path.exists(path):
                path = r"C:\Users\datng\AppData\Local\CapCut\Apps\CapCut.exe" # Best effort default

            # Restart
            if path and os.path.exists(path):
                subprocess.Popen([path], creationflags=0x08000000)
                log_status("retrying", 15, message="App launched, waiting for UI...")
                if self._wait_for_status("home", max_checks=30, interval=0.5):
                    return True
                raise RuntimeError("App restarted but home window did not appear in time")
        except Exception as e:
            log_status("error", 15, message=f"Failed to restart app: {e}")
        return False

    def find_and_click_draft(self, draft_name: str, draft_rank: int = 0, max_retries=5, retry_interval=5.0):
        last_err = None
        has_restarted = False
        scroll_attempts = 0
        retry_count = 0
        ocr_attempted = False
        
        while retry_count < max_retries:
            try:
                self.get_window(prefer="home")

                # ── Strategy 1: UIA exact FullDescription match ──
                text_ctrl = self.app.TextControl(
                    searchDepth=6,
                    Compare=desc_matcher(f"HomePageDraftTitle:{draft_name}", exact=True)
                )

                # ── Strategy 2: UIA fuzzy draft_title_matcher ──
                if not text_ctrl.Exists(0):
                    text_ctrl = self.app.TextControl(
                        searchDepth=12,
                        Compare=draft_title_matcher(draft_name)
                    )

                # ── Strategy 3: UIA descendant scan with score ──
                if not text_ctrl.Exists(0):
                    text_ctrl, seen_titles = self._find_draft_control_fallback(draft_name)

                # ── If UIA found a control, click it ──
                if text_ctrl is not None and (not hasattr(text_ctrl, 'Exists') or text_ctrl.Exists(0)):
                    self._click_draft_control(text_ctrl)
                    if self.app_status == "edit":
                        scroll_attempts = 0
                        return
                    # Click didn't transition to edit — fall through to OCR

                # ── Strategy 4: OCR-based visual matching (for opaque QML UI) ──
                if not ocr_attempted or retry_count > 0:
                    log_status("retrying", 15, message=f"UIA found no controls, trying OCR...")
                    click_x, click_y, matched_text, ocr_titles = self._find_draft_via_ocr(draft_name)
                    ocr_attempted = True

                    if click_x is not None:
                        self._click_draft_at_position(click_x, click_y, matched_text or draft_name)
                        if self.app_status == "edit":
                            return
                        # OCR found it but click didn't work — retry
                        log_status("retrying", 15, message=f"OCR clicked but didn't enter edit mode, retrying...")
                    else:
                        # OCR didn't find it either
                        if ocr_titles:
                            log_status("retrying", 15, message=f"OCR visible drafts: {', '.join(ocr_titles[:6])}")

                # ── Scroll or restart if nothing found ──
                visible_titles = self._visible_draft_titles()
                if visible_titles:
                    log_status("retrying", 15, message=f"Visible drafts: {', '.join(visible_titles[:6])}")

                if scroll_attempts < 2:
                    scroll_attempts += 1
                    log_status("retrying", 15, message=f"Draft not visible yet, scrolling list ({scroll_attempts}/2)")
                    self._scroll_draft_list(1)
                    ocr_attempted = False
                    time.sleep(0.8)
                    continue

                if not has_restarted:
                    if self._force_restart_app():
                        has_restarted = True
                        scroll_attempts = 0
                        ocr_attempted = False
                        continue

                screenshot = self._capture_debug_screenshot("draft_not_found")
                raise RuntimeError(f"Draft '{draft_name}' not found{' | Screenshot: ' + screenshot if screenshot else ''}")

            except Exception as e:
                last_err = e
                retry_count += 1
                if retry_count < max_retries:
                    log_status("retrying", 15, message=f"Retry {retry_count}: {e}")
                    time.sleep(retry_interval)
        if last_err is None:
            screenshot = self._capture_debug_screenshot("draft_not_found_final")
            raise RuntimeError(f"Draft '{draft_name}' not found after scrolling and restart{' | Screenshot: ' + screenshot if screenshot else ''}")
        raise last_err

    def _ocr_click_text_on_window(self, search_text, control=None):
        """Find text via OCR on the window and click it. Returns success bool."""
        try:
            if control:
                rect = control.BoundingRectangle
            else:
                rect = self.app.BoundingRectangle
            region = (int(rect.left), int(rect.top), int(rect.right - rect.left), int(rect.bottom - rect.top))
            ocr_lines = _ocr_screen_region(region)
            found, cx, cy, _ = _ocr_find_text_in_lines(ocr_lines, search_text, int(rect.left), int(rect.top))
            if found:
                pyautogui.click(cx, cy)
                return True
        except Exception:
            pass
        return False

    def _ocr_find_text_on_screen(self, search_text):
        """Find text via OCR on full screen. Returns (found, x, y)."""
        try:
            ocr_lines = _ocr_screen_region()
            found, cx, cy, _ = _ocr_find_text_in_lines(ocr_lines, search_text)
            return found, cx, cy
        except Exception:
            return False, None, None

    def click_export_button(self):
        if self.app_status == "pre_export":
            return
        self.get_window(prefer="edit")

        # Wait for project to finish loading
        self._wait_for_project_loaded()
        if self.app_status == "pre_export":
            return

        # Strategy 1: click the visible toolbar Export button first.
        if self._click_open_export_button():
            return

        # Strategy 3: OCR — find and click the green "Export" or "Post" button in top-right
        log_status("clicking_export", 30, message="Trying OCR to find Export/Post button...")
        for attempt in range(3):
            self._ensure_focus()
            if self._ocr_click_text_on_window("Export") or self._ocr_click_text_on_window("Post"):
                time.sleep(3)
                if self._detect_export_dialog_via_ocr():
                    self.app_status = "pre_export"
                    self.app_sub_status = "export_start"
                    return
                # Maybe Ctrl+E shortcut was captured instead, try again
                if self._wait_for_export_window(max_checks=3, interval=1.0):
                    return
            time.sleep(1)

        # Strategy 2: UIA button click (older CapCut)
        try:
            btn = self.app.TextControl(searchDepth=2, Compare=desc_matcher("MainWindowTitleBarExportBtn"))
            if btn.Exists(0):
                btn.Click(simulateMove=False)
                if self._wait_for_export_window(max_checks=3, interval=0.8) or self._detect_export_dialog_via_ocr():
                    try:
                        self.get_window(prefer="pre_export")
                    except Exception:
                        self.app_status = "pre_export"
                        self.app_sub_status = "export_start"
                    return
        except Exception:
            pass

        # Strategy 3: single Ctrl+E fallback.
        if self._try_open_export_shortcut():
            return

        # Strategy 4: final OCR sweep, but still constrained to the toolbar region.
        log_status("clicking_export", 30, message="Trying final toolbar OCR sweep for Export...")
        if self._click_open_export_button():
            return

        raise RuntimeError("Export dialog did not open after Ctrl+E, UIA btn, and OCR attempts")

    def get_original_export_path(self):
        # Try UIA first
        try:
            sib = self.app.TextControl(searchDepth=2, Compare=desc_matcher("ExportPath"))
            if sib.Exists(0):
                path_ctrl = sib.GetSiblingControl(lambda ctrl: True)
                if path_ctrl:
                    return path_ctrl.GetPropertyValue(30159)
        except Exception:
            pass
        # OCR fallback - can't reliably get path, return empty
        return ""

    # ── UI Cache: learn once, reuse for all drafts ──────────────────────

    # Known dropdown values for pattern matching
    _RESOLUTION_VALUES = {"480p", "720p", "1080p", "2k", "4k", "8k"}
    _FRAMERATE_VALUES = {"24fps", "25fps", "30fps", "50fps", "60fps"}
    _EXPORT_LAYOUT_VERSION = 3

    def _calibrate_export_dialog(self):
        """Learn the export dialog layout from the dialog region only."""
        if (
            self._ui_cache.get("_calibrated")
            and self._ui_cache.get("_export_layout_version") == self._EXPORT_LAYOUT_VERSION
        ):
            return True

        for key in (
            "resolution_label_y",
            "resolution_dropdown",
            "framerate_label_y",
            "framerate_dropdown",
            "settings_cancel",
            "export_button",
            "export_button_direct",
        ):
            self._ui_cache.pop(key, None)

        log_status("configuring", 38, message="Calibrating export dialog layout (one-time)...")
        region = self._get_export_dialog_region()
        if not region:
            log_status("configuring", 38, message="Calibration failed: export dialog region unavailable")
            return False
        region_left, region_top, region_width, _ = region
        ocr_lines = _ocr_screen_region(region, scale=0.9)
        if not ocr_lines:
            log_status("configuring", 38, message="Calibration failed: OCR returned no lines")
            return False

        # Log all OCR text for debugging
        all_texts = [l["text"].strip() for l in ocr_lines if l["text"].strip()]
        log_status("configuring", 38, message=f"OCR saw {len(all_texts)} lines: {all_texts[:10]}")

        # First pass: find labels and their Y positions
        res_label_y = None
        res_label_right_x = None
        fps_label_y = None
        fps_label_right_x = None

        for line in ocr_lines:
            text = line["text"].strip()
            text_lower = text.lower()
            if not line["words"]:
                continue
            words = line["words"]
            cx = region_left + int((min(w["x"] for w in words) + max(w["x"] + w["w"] for w in words)) / 2)
            cy = region_top + int((min(w["y"] for w in words) + max(w["y"] + w["h"] for w in words)) / 2)
            right_x = region_left + int(max(w["x"] + w["w"] for w in words))
            left_x = region_left + int(min(w["x"] for w in words))
            w_width = right_x - left_x

            # Resolution label
            if text_lower in ("resolution", "resolu tion") or ("resolution" in text_lower and len(text_lower) < 20):
                res_label_y = cy
                res_label_right_x = right_x
                self._ui_cache["resolution_label_y"] = cy
                log_status("configuring", 38, message=f"Found Resolution label at y={cy}, right_x={right_x}")
            # Frame rate label
            elif "frame rate" in text_lower or "framerate" in text_lower or "frame ra" in text_lower:
                fps_label_y = cy
                fps_label_right_x = right_x
                self._ui_cache["framerate_label_y"] = cy
                log_status("configuring", 38, message=f"Found Frame Rate label at y={cy}, right_x={right_x}")
            # Cancel button (bottom of export dialog)
            elif text_lower == "cancel":
                self._ui_cache["settings_cancel"] = [cx, cy]
                export_x = left_x - 15 - int(w_width * 0.6)
                self._ui_cache["export_button"] = [export_x, cy]
                log_status("configuring", 38, message=f"Found Cancel at ({cx},{cy}), Export at ({export_x},{cy})")
            # Export text that's a button
            elif text_lower == "export" and cy > self._ui_cache.get("resolution_label_y", 0) + 50:
                self._ui_cache["export_button_direct"] = [cx, cy]

        # Second pass: find combobox VALUES near labels (e.g. "480P" near Resolution)
        for line in ocr_lines:
            text = line["text"].strip()
            text_lower = text.lower()
            if not line["words"]:
                continue
            words = line["words"]
            cx = region_left + int((min(w["x"] for w in words) + max(w["x"] + w["w"] for w in words)) / 2)
            cy = region_top + int((min(w["y"] for w in words) + max(w["y"] + w["h"] for w in words)) / 2)

            # Resolution value: text like "480P" on the same Y as Resolution label
            if text_lower in self._RESOLUTION_VALUES and res_label_y and abs(cy - res_label_y) < 25:
                self._ui_cache["resolution_dropdown"] = [cx, cy]
                log_status("configuring", 38, message=f"Found resolution value '{text}' at ({cx},{cy}) → dropdown click target")
            # Framerate value: text like "30fps" on the same Y as Frame Rate label
            elif text_lower in self._FRAMERATE_VALUES and fps_label_y and abs(cy - fps_label_y) < 25:
                self._ui_cache["framerate_dropdown"] = [cx, cy]
                log_status("configuring", 38, message=f"Found framerate value '{text}' at ({cx},{cy}) → dropdown click target")

        # Fallback: if values not found, prefer the sibling dropdown X before
        # falling back to a generic dialog percentage. Resolution/FPS values sit
        # in the same right-side column, so sharing X is much safer than 0.83*W.
        if "resolution_dropdown" not in self._ui_cache and res_label_right_x and res_label_y:
            fallback_x = None
            sibling = self._ui_cache.get("framerate_dropdown")
            if isinstance(sibling, (list, tuple)) and len(sibling) >= 2:
                fallback_x = int(sibling[0])
            if fallback_x is None:
                fallback_x = min(
                    region_left + region_width - 120,
                    max(
                        res_label_right_x + 90,
                        region_left + int(region_width * 0.72),
                    ),
                )
            self._ui_cache["resolution_dropdown"] = [fallback_x, res_label_y]
            log_status("configuring", 38, message=f"Resolution value not found, using dialog fallback: ({fallback_x},{res_label_y})")
        if "framerate_dropdown" not in self._ui_cache and fps_label_right_x and fps_label_y:
            fallback_x = None
            sibling = self._ui_cache.get("resolution_dropdown")
            if isinstance(sibling, (list, tuple)) and len(sibling) >= 2:
                fallback_x = int(sibling[0])
            if fallback_x is None:
                fallback_x = min(
                    region_left + region_width - 120,
                    max(
                        fps_label_right_x + 90,
                        region_left + int(region_width * 0.72),
                    ),
                )
            self._ui_cache["framerate_dropdown"] = [fallback_x, fps_label_y]
            log_status("configuring", 38, message=f"Framerate value not found, using dialog fallback: ({fallback_x},{fps_label_y})")

        self._ui_cache["_calibrated"] = True
        self._ui_cache["_export_layout_version"] = self._EXPORT_LAYOUT_VERSION
        self._save_ui_cache()
        cached_keys = [k for k in self._ui_cache if not k.startswith("_")]
        log_status("configuring", 39, message=f"Calibrated {len(cached_keys)} positions: {', '.join(cached_keys)}")
        return True

    def _cached_click(self, cache_key, fallback_fn=None):
        """Click a cached position. Returns True if cache hit, False otherwise."""
        pos = self._ui_cache.get(cache_key)
        if pos:
            x, y = pos[0], pos[1] if isinstance(pos, (list, tuple)) else (pos, pos)
            pyautogui.click(x, y)
            return True
        if fallback_fn:
            return fallback_fn()
        return False

    def _find_dropdown_option(self, ocr_lines, target_text, min_y=0):
        """Find EXACT text match in dropdown options. No skeleton/fuzzy matching.
        Dropdown options are simple ASCII labels (480P, 1080P, 30fps, 60fps).
        Returns (cx, cy, matched_text) or None."""
        target_lower = target_text.lower().strip()
        for line in ocr_lines:
            line_text = line["text"].strip().lower()
            # Exact match only — skeleton matching breaks resolution matching
            # (e.g. skeleton('1080p') == skeleton('480p') == 'op')
            if line_text == target_lower and line["words"]:
                words = line["words"]
                cx = int((min(w["x"] for w in words) + max(w["x"]+w["w"] for w in words)) / 2)
                cy = int((min(w["y"] for w in words) + max(w["y"]+w["h"] for w in words)) / 2)
                if cy > min_y:
                    return (cx, cy, line["text"].strip())
        return None

    def _read_current_resolution(self):
        """Read the current resolution value shown in the export dialog via OCR.
        Returns the matched resolution string (e.g. '1080p') or None."""
        try:
            res_y = self._ui_cache.get("resolution_label_y")
            if not res_y:
                return None
            full = self._get_export_dialog_region()
            if not full:
                return None
            left, top, width, height = full
            strip_top = max(top, res_y - 28)
            strip_height = min(60, top + height - strip_top)
            strip_left = left + int(width * 0.48)
            strip = (strip_left, strip_top, max(160, int(width * 0.42)), strip_height)
            ocr_lines = _ocr_screen_region(strip, scale=1.0)
            for line in ocr_lines:
                text = line["text"].strip().lower()
                if text in self._RESOLUTION_VALUES:
                    return text
        except Exception:
            pass
        return None

    def _read_current_framerate(self):
        """Read the current framerate value shown in the export dialog via OCR."""
        try:
            fps_y = self._ui_cache.get("framerate_label_y")
            if not fps_y:
                return None
            full = self._get_export_dialog_region()
            if not full:
                return None
            left, top, width, height = full
            strip_top = max(top, fps_y - 28)
            strip_height = min(60, top + height - strip_top)
            strip_left = left + int(width * 0.48)
            strip = (strip_left, strip_top, max(160, int(width * 0.42)), strip_height)
            ocr_lines = _ocr_screen_region(strip, scale=1.0)
            for line in ocr_lines:
                text = line["text"].strip().lower()
                if text in self._FRAMERATE_VALUES:
                    return text
        except Exception:
            pass
        return None

    def set_resolution(self, resolution):
        if not resolution:
            return
        target_lower = resolution.lower()
        log_status("configuring", 40, message=f"Setting resolution to {resolution}")

        # Strategy 1: UIA (fast, no OCR)
        try:
            group = self.app.GroupControl(searchDepth=1, Compare=class_name_matcher("PanelSettingsGroup_QMLTYPE"))
            if group.Exists(0):
                res_btn = group.TextControl(searchDepth=2, Compare=desc_matcher("ExportSharpnessInput"))
                if res_btn.Exists(0.5):
                    res_btn.Click(simulateMove=False)
                    time.sleep(0.5)
                    item = self.app.TextControl(searchDepth=2, Compare=desc_matcher(resolution))
                    if item.Exists(0.5):
                        item.Click(simulateMove=False)
                    time.sleep(0.5)
                    log_status("configuring", 41, message=f"Resolution {resolution} selected via UIA")
                    return
        except Exception:
            pass

        # Strategy 2: dialog-only OCR fallback
        self._calibrate_export_dialog()

        # Check current resolution — maybe already correct
        current = self._read_current_resolution()
        if current and current == target_lower:
            log_status("configuring", 41, message=f"Resolution already {resolution}, skipping")
            return
        log_status("configuring", 40, message=f"Current resolution: {current or 'unknown'}, need {resolution}")

        # Strategy 3: Open dropdown + OCR click the exact option text
        all_res_options = ["480p", "720p", "1080p", "2k", "4k", "8k"]
        target_index = None
        for idx, opt in enumerate(all_res_options):
            if opt == target_lower or opt == target_lower.replace("p", ""):
                target_index = idx
                break

        try:
            dialog_region = self._get_export_dialog_region()
            if not dialog_region:
                log_status("configuring", 41, message="Resolution error: export dialog region unavailable")
                return
            dialog_left, dialog_top, dialog_width, dialog_height = dialog_region
            res_drop = self._ui_cache.get("resolution_dropdown")
            label_y = self._ui_cache.get("resolution_label_y", 0)
            base_x = res_drop[0] if res_drop else dialog_left + int(dialog_width * 0.83)
            base_y = res_drop[1] if res_drop else (label_y or dialog_top + int(dialog_height * 0.38))
            dropdown_region = (
                max(dialog_left + int(dialog_width * 0.58), base_x - 220),
                max(dialog_top + 100, base_y - 10),
                min(360, dialog_left + dialog_width - max(dialog_left + int(dialog_width * 0.58), base_x - 220) - 16),
                min(280, dialog_top + dialog_height - max(dialog_top + 100, base_y - 10) - 20),
            )

            dropdown_opened = False
            for offset_x in [0, 22, -22, 44, -44]:
                click_x = base_x + offset_x
                log_status("configuring", 40, message=f"Clicking dropdown at ({click_x},{base_y})")
                pyautogui.click(click_x, base_y)
                time.sleep(0.7)

                ocr_lines = _ocr_screen_region(dropdown_region, scale=1.0)
                all_texts = [l["text"].strip().lower() for l in ocr_lines if l["text"].strip()]
                visible_opts = [opt for opt in all_res_options if opt in " ".join(all_texts)]

                if len(visible_opts) >= 3:
                    log_status("configuring", 40, message=f"Dropdown opened! Options: {visible_opts}")
                    dropdown_opened = True
                    self._ui_cache["resolution_dropdown"] = [click_x, base_y]
                    self._save_ui_cache()

                    # Try direct OCR click on the target resolution text
                    for line in ocr_lines:
                        line_text = line["text"].strip().lower()
                        if line_text == target_lower and line["words"]:
                            words = line["words"]
                            cx = dropdown_region[0] + int((min(w["x"] for w in words) + max(w["x"] + w["w"] for w in words)) / 2)
                            cy = dropdown_region[1] + int((min(w["y"] for w in words) + max(w["y"] + w["h"] for w in words)) / 2)
                            if cy > base_y + 10:
                                log_status("configuring", 41, message=f"OCR clicking '{target_lower}' at ({cx},{cy})")
                                pyautogui.click(cx, cy)
                                time.sleep(0.5)
                                # Verify
                                verify = self._read_current_resolution()
                                log_status("configuring", 41, message=f"After click: resolution = {verify or 'unknown'}")
                                if verify and verify == target_lower:
                                    return
                                log_status("configuring", 41, message=f"OCR click didn't work, trying keyboard")

                    # Fallback: keyboard navigation
                    if target_index is not None:
                        # Re-open dropdown if OCR click closed it
                        if not dropdown_opened:
                            pyautogui.click(click_x, base_y)
                            time.sleep(0.8)
                        log_status("configuring", 40, message=f"Keyboard: Up×8 then Down×{target_index} for {resolution}")
                        # Force to top of list
                        for _ in range(8):
                            pyautogui.press("up")
                            time.sleep(0.05)
                        # Navigate down to target
                        for _ in range(target_index):
                            pyautogui.press("down")
                            time.sleep(0.15)
                        pyautogui.press("enter")
                        time.sleep(0.5)

                        # VERIFY with OCR what we actually selected
                        verify = self._read_current_resolution()
                        log_status("configuring", 41, message=f"After keyboard: resolution = {verify or 'unknown'} (wanted {target_lower})")
                        if verify and verify == target_lower:
                            return
                        elif verify:
                            log_status("configuring", 41, message=f"WRONG resolution {verify}! Retrying...")
                            # Try once more with corrected index
                            pyautogui.click(click_x, base_y)
                            time.sleep(0.8)
                            # Read dropdown options to find actual order
                            ocr2 = _ocr_screen_region(dropdown_region, scale=1.0)
                            dropdown_items = []
                            for line in ocr2:
                                lt = line["text"].strip().lower()
                                if lt in all_res_options and line["words"]:
                                    wy = int((min(w["y"] for w in line["words"]) + max(w["y"]+w["h"] for w in line["words"])) / 2)
                                    dropdown_items.append((wy, lt))
                            dropdown_items.sort()  # Sort by Y position (top to bottom)
                            actual_order = [item[1] for item in dropdown_items]
                            log_status("configuring", 40, message=f"Actual dropdown order: {actual_order}")
                            # Find correct index in actual order
                            if target_lower in actual_order:
                                correct_idx = actual_order.index(target_lower)
                                log_status("configuring", 40, message=f"Correct index: {correct_idx} (was using {target_index})")
                                for _ in range(8):
                                    pyautogui.press("up")
                                    time.sleep(0.05)
                                for _ in range(correct_idx):
                                    pyautogui.press("down")
                                    time.sleep(0.15)
                                pyautogui.press("enter")
                                time.sleep(0.5)
                                verify2 = self._read_current_resolution()
                                log_status("configuring", 41, message=f"After retry: resolution = {verify2 or 'unknown'}")
                            else:
                                pyautogui.press("escape")
                                time.sleep(0.3)
                        return
                    break
                else:
                    log_status("configuring", 40, message=f"Dropdown not opened (saw: {all_texts[:5]})")
                    # Do not hit Escape here: if the click missed, Escape closes the
                    # entire export dialog and drops us back into the editor.
                    time.sleep(0.2)

            if not dropdown_opened:
                # Last resort: re-calibrate from scratch
                log_status("configuring", 41, message=f"Dropdown failed, re-calibrating...")
                self._ui_cache.pop("_calibrated", None)
                self._ui_cache.pop("resolution_dropdown", None)
                self._ui_cache.pop("_export_layout_version", None)
                self._save_ui_cache()
                self._calibrate_export_dialog()
                log_status("configuring", 41, message=f"WARNING: Could not set resolution '{resolution}'")
        except Exception as e:
            log_status("configuring", 41, message=f"Resolution error: {e}")

    def set_framerate(self, framerate):
        if not framerate:
            return
        # Strategy 1: UIA (fast, no OCR)
        try:
            group = self.app.GroupControl(searchDepth=1, Compare=class_name_matcher("PanelSettingsGroup_QMLTYPE"))
            if group.Exists(0):
                fr_btn = group.TextControl(searchDepth=2, Compare=desc_matcher("FrameRateInput"))
                if fr_btn.Exists(0.5):
                    fr_btn.Click(simulateMove=False)
                    time.sleep(0.5)
                    item = self.app.TextControl(searchDepth=2, Compare=desc_matcher(framerate))
                    if item.Exists(0.5):
                        item.Click(simulateMove=False)
                    time.sleep(0.5)
                    log_status("configuring", 43, message=f"Framerate {framerate} selected via UIA")
                    return
        except Exception:
            pass

        # Strategy 2: Cached position (instant, no OCR)
        fps_num = framerate.lower().replace("fps", "")
        cache_key = f"fps_option_{framerate}"
        if cache_key in self._ui_cache and "framerate_dropdown" in self._ui_cache:
            log_status("configuring", 42, message=f"Setting framerate to {framerate} (cached)")
            self._cached_click("framerate_dropdown")
            time.sleep(0.5)
            self._cached_click(cache_key)
            time.sleep(0.5)
            log_status("configuring", 43, message=f"Framerate {framerate} selected from cache")
            return

        # Strategy 3: Calibrate + OCR dropdown options (first time only)
        log_status("configuring", 42, message=f"Setting framerate to {framerate} via OCR")
        self._calibrate_export_dialog()
        current = self._read_current_framerate()
        if current and current == framerate.lower():
            log_status("configuring", 43, message=f"Framerate already {framerate}, skipping")
            return
        
        all_fps_options = ["24fps", "25fps", "30fps", "50fps", "60fps"]
        target_index = None
        for idx, opt in enumerate(all_fps_options):
            if opt == framerate.lower() or opt == f"{framerate.lower()}fps":
                target_index = idx
                break

        try:
            if "framerate_dropdown" in self._ui_cache:
                pos = self._ui_cache["framerate_dropdown"]
                log_status("configuring", 42, message=f"Clicking framerate dropdown at ({pos[0]},{pos[1]})")
                self._cached_click("framerate_dropdown")
            else:
                log_status("configuring", 42, message="Framerate dropdown not calibrated, scanning...")
                dialog_region = self._get_export_dialog_region()
                ocr_lines = _ocr_screen_region(dialog_region, scale=0.9)
                found_label, anchor_x, anchor_y, _ = _ocr_find_label_anchor(ocr_lines, "Frame rate")
                if found_label:
                    dialog_left, dialog_top, dialog_width, _ = dialog_region
                    anchor_x += dialog_left
                    anchor_y += dialog_top
                    click_x = max(anchor_x + 100, dialog_left + int(dialog_width * 0.83))
                    self._ui_cache["framerate_dropdown"] = [click_x, anchor_y]
                    pyautogui.click(click_x, anchor_y)
                else:
                    log_status("configuring", 42, message="ERROR: Frame Rate label not found")
                    return
            time.sleep(0.8)

            # Navigate via keyboard to avoid clicking the label by mistake
            if target_index is not None:
                log_status("configuring", 42, message=f"Keyboard selecting: Home + Down×{target_index} for {framerate}")
                pyautogui.press("home")
                time.sleep(0.3)
                for _ in range(5):
                    pyautogui.press("up")
                    time.sleep(0.05)
                for _ in range(target_index):
                    pyautogui.press("down")
                    time.sleep(0.15)
                pyautogui.press("enter")
                time.sleep(0.5)
                log_status("configuring", 43, message=f"Framerate {framerate} selected via keyboard (index {target_index})")
                return
                
            log_status("configuring", 43, message=f"WARNING: Could not find '{framerate}' index")
        except Exception as e:
            log_status("configuring", 43, message=f"Framerate selection error: {e}")

    def click_final_export(self):
        """Click the Export button in the export settings dialog.
        Uses cached position if available, otherwise OCR with Cancel-anchor strategy."""
        try:
            self.get_window(prefer="pre_export")
        except Exception:
            pass

        # Try UIA first (fast, no OCR)
        try:
            btn = self.app.TextControl(searchDepth=2, Compare=desc_matcher("ExportOkBtn", exact=True))
            if btn.Exists(0):
                btn.Click(simulateMove=False)
                time.sleep(3)
                pyautogui.press("enter")  # Dismiss any popup
                time.sleep(2)
                return
        except Exception:
            pass

        # Strategy 2: Cached Export button position (instant, no OCR)
        export_pos = self._ui_cache.get("export_button") or self._ui_cache.get("export_button_direct")
        if export_pos:
            ex, ey = export_pos[0], export_pos[1]
            log_status("exporting", 50, message=f"Clicking Export at cached ({ex},{ey})")
            pyautogui.click(ex, ey)
            time.sleep(5)
            pyautogui.press("enter")  # Dismiss any popup
            time.sleep(3)
            return

        # Strategy 3: OCR Cancel-anchor (first time — calibrate and cache)
        log_status("exporting", 50, message="Finding Export via Cancel anchor...")
        self._calibrate_export_dialog()
        export_pos = self._ui_cache.get("export_button") or self._ui_cache.get("export_button_direct")
        if export_pos:
            ex, ey = export_pos[0], export_pos[1]
            log_status("exporting", 50, message=f"Clicking Export at ({ex},{ey})")
            pyautogui.click(ex, ey)
            time.sleep(5)
            pyautogui.press("enter")
            time.sleep(3)
            return

        # Strategy 4: OCR the bottom strip only and click Export / derive from Cancel.
        try:
            region = self._get_bottom_strip_region()
            if region:
                ocr_lines = _ocr_screen_region(region, scale=1.0)
                found, cx, cy, _ = _ocr_find_text_in_lines(ocr_lines, "Export", region[0], region[1])
                if found:
                    self._ui_cache["export_button_direct"] = [cx, cy]
                    self._save_ui_cache()
                    log_status("exporting", 50, message=f"Clicking Export from bottom strip at ({cx},{cy})")
                    pyautogui.click(cx, cy)
                    time.sleep(3)
                    pyautogui.press("enter")
                    time.sleep(2)
                    return

                cancel_found, cancel_x, cancel_y, _ = _ocr_find_text_in_lines(ocr_lines, "Cancel", region[0], region[1])
                if cancel_found:
                    export_x = cancel_x - 105
                    export_y = cancel_y
                    self._ui_cache["settings_cancel"] = [cancel_x, cancel_y]
                    self._ui_cache["export_button"] = [export_x, export_y]
                    self._save_ui_cache()
                    log_status("exporting", 50, message=f"Cancel found at ({cancel_x},{cancel_y}), clicking Export at ({export_x},{export_y})")
                    pyautogui.click(export_x, export_y)
                    time.sleep(3)
                    pyautogui.press("enter")
                    time.sleep(2)
                    return
        except Exception:
            pass

        # Strategy 5: relative click on the expected Export button area.
        try:
            region = self._get_export_dialog_region()
            if region:
                left, top, width, height = region
                export_x = left + int(width * 0.82)
                export_y = top + int(height * 0.94)
                log_status("exporting", 50, message=f"Using relative Export fallback at ({export_x},{export_y})")
                pyautogui.click(export_x, export_y)
                time.sleep(3)
                pyautogui.press("enter")
                time.sleep(2)
                return
        except Exception:
            pass

        # Final fallback: just press Enter (might work if Export has focus)
        log_status("exporting", 50, message="Export position not found, pressing Enter...")
        self._ensure_focus()
        pyautogui.press("enter")
        time.sleep(5)

    def _get_export_dialog_region(self):
        """Approximate the centered export dialog, not the whole CapCut window."""
        try:
            rect = self.app.BoundingRectangle
            left = int(rect.left)
            top = int(rect.top)
            width = int(rect.right - rect.left)
            height = int(rect.bottom - rect.top)

            dialog_width = max(820, int(width * 0.47))
            dialog_height = max(720, int(height * 0.84))
            dialog_left = left + int((width - dialog_width) / 2)
            dialog_top = top + int((height - dialog_height) / 2)

            dialog_left = max(left, dialog_left)
            dialog_top = max(top, dialog_top)
            dialog_width = min(dialog_width, left + width - dialog_left)
            dialog_height = min(dialog_height, top + height - dialog_top)
            return (dialog_left, dialog_top, dialog_width, dialog_height)
        except Exception:
            return None

    def _get_progress_strip_region(self):
        """Get a focused OCR region: a narrow horizontal strip in the center of the dialog
        where the export progress bar and % text appear. ~200px tall centered vertically.
        This is MUCH faster to OCR than the full window."""
        full = self._get_export_dialog_region()
        if not full:
            return None
        left, top, width, height = full
        # Progress bar is typically in the center-to-lower portion of the export dialog
        # Use a 200px strip centered at ~55% from top (slightly below center)
        strip_h = 200
        strip_top = top + int(height * 0.35)
        # Clamp to window bounds
        if strip_top + strip_h > top + height:
            strip_top = top + height - strip_h
        return (left, strip_top, width, strip_h)

    def wait_for_completion(self, timeout):
        """Wait for export to finish. Returns a string indicating HOW completion was detected:
        - 'uia_close_btn'    : UIA found ExportSucceedCloseBtn
        - 'ocr_success'      : OCR found success keywords (successfully, open folder, etc.)
        - 'share_dialog'     : Share/publish dialog detected (tiktok+cancel)
        - 'settings_returned': Export settings dialog re-appeared after progress was seen
        - 'progress_gone'    : Progress % disappeared for 3 consecutive checks

        OCR optimization: uses a small center strip (~200px) for fast progress % detection.
        Only does full-window OCR every 3rd poll or when progress disappears (for completion keywords).
        """
        start = time.time()
        last_progress_log = 0
        had_export_progress = False   # True once we saw a % value on screen
        no_progress_count = 0          # Consecutive checks with no % after we had one
        poll_count = 0                 # Total poll iterations
        poll_interval = 8              # Balanced OCR interval
        retry_export_window = 20       # Only allow re-clicking Export in the first seconds
        min_export_duration = 15       # Don't declare completion before this many seconds
        completion_reason = "unknown"

        while True:
            elapsed = time.time() - start
            poll_count += 1
            if elapsed > timeout:
                raise RuntimeError(f"Export timed out after {timeout}s")

            # ── Check 1: UIA (fast, low-cost) ──
            try:
                close_btn = self.app.TextControl(searchDepth=2, Compare=desc_matcher("ExportSucceedCloseBtn"))
                if close_btn.Exists(0):
                    log_status("exporting", 95, message="Export completed (UIA close btn found)")
                    completion_reason = "uia_close_btn"
                    break
            except Exception:
                pass

            # ── Check 2: OCR ──
            # Decide whether to do a fast (small region) or full (whole window) OCR:
            #   - Fast: small center strip, only checks for progress %
            #   - Full: entire window, checks for progress %, settings keywords, success keywords
            # Do FULL scan when:
            #   1. Progress hasn't been seen yet (need to check if still on settings dialog)
            #   2. Progress just disappeared (need to check if completion/share dialog appeared)
            #   3. Every 3rd poll (periodic full check to catch edge cases)
            #   4. Past minimum export duration and no_progress_count > 0 (verifying completion)
            need_full_scan = (
                not had_export_progress or      # Haven't seen progress yet
                no_progress_count > 0 or        # Progress recently disappeared
                poll_count % 3 == 0 or           # Every 3rd poll
                elapsed < retry_export_window    # Early phase, might need to retry Export
            )

            try:
                if need_full_scan:
                    region = self._get_export_dialog_region()
                else:
                    region = self._get_progress_strip_region()

                ocr_lines = _ocr_screen_region(region)
                all_text = " ".join(l["text"].lower() for l in ocr_lines)

                # ── Detect export progress % (always checked) ──
                found_pct = False
                for line in ocr_lines:
                    text = line["text"].strip()
                    if "%" in text:
                        found_pct = True
                        had_export_progress = True
                        no_progress_count = 0
                        for part in text.replace("%", " ").split():
                            try:
                                pct = int(part)
                                if 0 <= pct <= 100:
                                    progress = min(95, int(50 + pct * 0.45))
                                    if time.time() - last_progress_log > 8:
                                        log_status("exporting", progress, eta_seconds=int(timeout - elapsed), export_pct=pct)
                                        last_progress_log = time.time()
                                    break
                            except ValueError:
                                continue

                # ── Full-scan-only checks (completion, settings, share) ──
                if need_full_scan:
                    # Success keywords — phrases that ONLY appear on completion/share dialog
                    success_keywords = [
                        "successfully",        # "Exported successfully"
                        "open folder",         # Completion dialog button
                        "open in folder",      # Completion dialog button
                        "export another",      # Some versions have this
                        "video is saved",      # Share dialog: "Video is saved to your desktop"
                        "share it now",        # Share dialog: "You can share it now"
                    ]
                    if elapsed > min_export_duration and any(kw in all_text for kw in success_keywords):
                        matched = [kw for kw in success_keywords if kw in all_text]
                        log_status("exporting", 95, message=f"Export completed (OCR: '{matched[0]}')")
                        completion_reason = "ocr_success"
                        break

                    # TikTok/YouTube share dialog — only if BOTH tiktok AND cancel visible
                    if elapsed > min_export_duration and "tiktok" in all_text and "cancel" in all_text:
                        log_status("exporting", 95, message="Export completed (share dialog: tiktok+cancel)")
                        completion_reason = "share_dialog"
                        break

                    # Check if still on settings dialog (export hasn't started)
                    settings_keywords = ["resolution", "frame rate", "bit rate", "codec"]
                    has_settings = any(kw in all_text for kw in settings_keywords)
                    if has_settings and not found_pct and not had_export_progress and elapsed <= retry_export_window:
                        log_status("exporting", 55, message="Still on settings dialog, retrying Export click...")
                        try:
                            self.click_final_export()
                        except Exception:
                            pass
                        continue

                    # Settings dialog returned AFTER we saw progress → export done
                    # Require 3 consecutive checks to avoid false positives
                    if has_settings and had_export_progress and not found_pct and elapsed > min_export_duration:
                        no_progress_count += 1
                        if no_progress_count >= 3:
                            log_status("exporting", 95, message="Export finished (settings visible after progress, 3 checks)")
                            completion_reason = "settings_returned"
                            break

                # ── Track progress disappearance (both fast and full scans) ──
                if had_export_progress and not found_pct:
                    no_progress_count += 1
                    if no_progress_count >= 3:
                        # Only declare completion on a FULL scan (to avoid false positives from small region)
                        if need_full_scan:
                            log_status("exporting", 95, message=f"Export completed (no progress for {no_progress_count} checks)")
                            completion_reason = "progress_gone"
                            break
                        # else: will trigger full scan next iteration (no_progress_count > 0)
                elif found_pct:
                    no_progress_count = 0
            except Exception:
                pass

            # Periodic status log
            if time.time() - last_progress_log > 20:
                progress = min(95, int(60 + (elapsed / timeout) * 35))
                scan_type = "full" if need_full_scan else "fast"
                log_status("exporting", progress, eta_seconds=int(timeout - elapsed),
                          message=f"Waiting... (progress_seen={had_export_progress}, no_pct_streak={no_progress_count}, scan={scan_type})")
                last_progress_log = time.time()

            time.sleep(poll_interval)
        time.sleep(2)
        return completion_reason

    def _get_bottom_strip_region(self):
        """Get a focused OCR region: bottom ~200px strip of the dialog.
        Cancel/Export buttons are always at the bottom of CapCut dialogs."""
        full = self._get_export_dialog_region()
        if not full:
            return None
        left, top, width, height = full
        strip_h = min(200, height)
        return (left, top + height - strip_h, width, strip_h)

    def _dismiss_share_dialog(self):
        """Dismiss the post-export share/publish dialog (TikTok/YouTube sharing).
        Uses cached Cancel position if available (instant for draft 2+)."""
        log_status("finishing", 96, message="Dismissing share dialog...")

        # Strategy 1: Use cached share Cancel position (instant, no OCR)
        if "share_cancel" in self._ui_cache:
            cx, cy = self._ui_cache["share_cancel"]
            log_status("finishing", 96, message=f"Clicking cached share Cancel at ({cx},{cy})")
            pyautogui.click(cx, cy)
            time.sleep(2)
            # Verify it's gone with one quick check — use bottom strip only
            try:
                region = self._get_bottom_strip_region()
                ocr_lines = _ocr_screen_region(region)
                all_text = " ".join(l["text"].lower() for l in ocr_lines)
                if not any(kw in all_text for kw in ["video is saved", "share it now", "tiktok"]):
                    return True
                # Still there — click again
                pyautogui.click(cx, cy)
                time.sleep(2)
                return True
            except Exception:
                return True

        # Strategy 2: OCR bottom strip to find Cancel and cache its position
        region = self._get_bottom_strip_region()
        for attempt in range(3):
            try:
                ocr_lines = _ocr_screen_region(region)
                all_text = " ".join(l["text"].lower() for l in ocr_lines)
                share_indicators = ["video is saved", "share it now", "tiktok", "youtube", "cancel"]
                if not any(kw in all_text for kw in share_indicators):
                    return True
                for line in ocr_lines:
                    line_text = line["text"].strip().lower()
                    if line_text == "cancel" and line["words"]:
                        words = line["words"]
                        # Coordinates from bottom strip are relative to strip, need to add strip offset
                        r = region or (0, 0, 0, 0)
                        cx = r[0] + int((min(w["x"] for w in words) + max(w["x"]+w["w"] for w in words)) / 2)
                        cy = r[1] + int((min(w["y"] for w in words) + max(w["y"]+w["h"] for w in words)) / 2)
                        # Cache for next exports
                        self._ui_cache["share_cancel"] = [cx, cy]
                        self._save_ui_cache()
                        log_status("finishing", 96, message=f"Clicking Cancel on share dialog at ({cx},{cy}), position cached")
                        pyautogui.click(cx, cy)
                        time.sleep(2)
                        break
                else:
                    log_status("finishing", 96, message=f"Cancel not found, pressing Escape (attempt {attempt+1})")
                    self._ensure_focus()
                    pyautogui.press("escape")
                    time.sleep(2)
            except Exception as e:
                log_status("finishing", 96, message=f"Share dialog dismiss error: {e}")
                time.sleep(1)

        # Final fallback
        try:
            self._ensure_focus()
            pyautogui.press("escape")
            time.sleep(1)
        except Exception:
            pass
        return True

    def _click_share_cancel(self):
        """Quick helper: click share dialog Cancel using cache or OCR."""
        if "share_cancel" in self._ui_cache:
            cx, cy = self._ui_cache["share_cancel"]
            pyautogui.click(cx, cy)
            return True
        # Fallback: try Escape
        try:
            self._ensure_focus()
            pyautogui.press("escape")
        except Exception:
            pass
        return False

    def _dismiss_settings_dialog(self):
        """Close the export settings dialog by clicking its Cancel button.
        This is needed when export finishes and the settings dialog reappears
        (detected as 'settings_returned' by wait_for_completion)."""
        log_status("finishing", 96, message="Closing export settings dialog...")

        # Strategy 1: Cached Cancel button position (instant, no OCR)
        if "settings_cancel" in self._ui_cache:
            cx, cy = self._ui_cache["settings_cancel"]
            log_status("finishing", 96, message=f"Clicking cached settings Cancel at ({cx},{cy})")
            pyautogui.click(cx, cy)
            time.sleep(2)
            return True

        # Strategy 2: OCR bottom strip to find Cancel button (faster than full screen)
        try:
            region = self._get_bottom_strip_region()
            ocr_lines = _ocr_screen_region(region)
            for line in ocr_lines:
                line_text = line["text"].strip().lower()
                if line_text == "cancel" and line["words"]:
                    words = line["words"]
                    r = region or (0, 0, 0, 0)
                    cx = r[0] + int((min(w["x"] for w in words) + max(w["x"]+w["w"] for w in words)) / 2)
                    cy = r[1] + int((min(w["y"] for w in words) + max(w["y"]+w["h"] for w in words)) / 2)
                    log_status("finishing", 96, message=f"Clicking Cancel at ({cx},{cy})")
                    pyautogui.click(cx, cy)
                    time.sleep(2)
                    return True
        except Exception:
            pass

        # Strategy 3: Press Escape as fallback
        log_status("finishing", 96, message="Cancel not found, pressing Escape...")
        self._ensure_focus()
        pyautogui.press("escape")
        time.sleep(2)
        return True

    def return_to_home(self, completion_reason="unknown"):
        """Return to CapCut home after export completes.
        Uses PostMessage to send Ctrl+W → Ctrl+Alt+Q DIRECTLY to CapCut window.
        This BYPASSES Windows focus restrictions — no need for foreground focus."""

        # ── Step 1: Ctrl+W to close "Video is saved" share dialog ──
        log_status("finishing", 96, message="Sending Ctrl+W via PostMessage (no focus needed)...")
        self._post_hotkey("ctrl", "w")
        time.sleep(2.0)

        # ── Step 2: Ctrl+Alt+Q to exit edit → home ──
        log_status("finishing", 97, message="Sending Ctrl+Alt+Q via PostMessage...")
        self._post_hotkey("ctrl", "alt", "q")
        time.sleep(3.0)

        # ── Step 3: Lightweight home check ──
        if self._quick_check_home():
            log_status("finishing", 98, message="Home screen ready.")
            return

        # ── Retry once ──
        log_status("finishing", 97, message="Home not detected, retrying PostMessage...")
        self._post_hotkey("ctrl", "w")
        time.sleep(2.0)
        self._post_hotkey("ctrl", "alt", "q")
        time.sleep(3.0)

        if self._quick_check_home():
            log_status("finishing", 98, message="Home screen ready after retry.")
            return

        # ── Nuclear fallback: kill & restart CapCut ──
        log_status("finishing", 97, message="PostMessage failed, killing & restarting CapCut...")
        if self._force_restart_app():
            log_status("finishing", 98, message="CapCut restarted, home screen ready.")
            return

        raise RuntimeError("Could not return to home after export")

    def _refresh_app_handle(self):
        """Re-find the CapCut window handle. Quick, no OCR.
        After share dialog closes or edit window changes state,
        self.app might point to a dead/stale handle."""
        try:
            root = uia.GetRootControl()
            for child in root.GetChildren():
                try:
                    if child.Name == self.config["window_name"]:
                        self.app = child
                        return
                except Exception:
                    continue
        except Exception:
            pass

    def _quick_check_home(self):
        """Fast home screen check — UIA window list only, ZERO OCR.
        CRITICAL: Returns False if BOTH home and edit windows exist!
        (That means the edit window wasn't properly closed.)"""
        has_edit = False
        home_window = None
        capcut_count = 0
        try:
            root = uia.GetRootControl()
            for child in root.GetChildren():
                try:
                    if child.Name != self.config["window_name"]:
                        continue
                    capcut_count += 1
                    class_name = child.ClassName.lower()
                    if self.config["home_class"] in class_name:
                        home_window = child
                    elif self.config["main_class"] in class_name:
                        has_edit = True
                    else:
                        # Generic class — count it but don't assume
                        pass
                except Exception:
                    continue
        except Exception:
            pass

        # MUST have a home window AND no edit window
        # If both exist, the edit window is still open (duplicate window problem)
        if home_window and not has_edit and capcut_count <= 1:
            self.app = home_window
            self.app_status = "home"
            return True

        # Home found but edit also exists — NOT truly home!
        if home_window and (has_edit or capcut_count > 1):
            log_status("finishing", 97, message=f"Home found but edit still open ({capcut_count} CapCut windows). NOT home yet.")
            return False

        return False

    def switch_to_home(self):
        """Navigate to CapCut home screen from any state.
        Uses PostMessage to bypass focus restrictions."""
        for attempt in range(5):
            # Fast check: already home?
            if self._quick_check_home():
                self._ensure_focus()
                return

            # Not home — send keys via PostMessage (no focus needed)
            log_status("finishing", 97, message=f"Not on home (attempt {attempt+1}), PostMessage Ctrl+W → Ctrl+Alt+Q...")
            self._post_hotkey("ctrl", "w")
            time.sleep(2.0)
            self._post_hotkey("ctrl", "alt", "q")
            time.sleep(3.0)

            if self._quick_check_home():
                return

        # All attempts failed — nuclear: kill & restart
        log_status("finishing", 97, message="All PostMessage attempts failed, killing & restarting CapCut...")
        if self._force_restart_app():
            return
        raise RuntimeError("Could not return to home page after export")

    def export_draft(self, draft_name, draft_rank=0, output_path=None, resolution=None, framerate=None, timeout=1200):
        log_status("starting", 5, draft_name=draft_name)

        self.switch_to_home()
        original_path = None

        for i in range(16):
            try:
                self._ensure_focus()
            except Exception:
                pass

            if self.app_status == "home":
                log_status("finding_draft", 10, step=i)
                self.find_and_click_draft(draft_name, draft_rank=draft_rank)

            elif self.app_status == "edit":
                log_status("clicking_export", 30, step=i)
                self.click_export_button()

            elif self.app_status == "pre_export":
                if self.app_sub_status == "export_start":
                    log_status("configuring", 40, step=i)
                    log_status("configuring", 40, message="Verifying export dialog is still visible...")
                    
                    # FAST PATH: Don't waste 50s searching for a separate export popup window.
                    # The export dialog opened by Ctrl+E is a MODAL OVERLAY on the Edit window.
                    # Just verify it's still visible with a quick OCR check.
                    dialog_visible = self._detect_export_dialog_via_ocr()
                    
                    if not dialog_visible:
                        # Dialog may have closed during the wait. Re-open it.
                        log_status("configuring", 40, message="Export dialog vanished! Re-opening with Ctrl+E...")
                        self._ensure_focus()
                        pyautogui.hotkey("ctrl", "e")
                        time.sleep(2.0)
                        dialog_visible = self._detect_export_dialog_via_ocr()
                        if not dialog_visible:
                            # Still no dialog — fall back to slow rebind as last resort
                            log_status("configuring", 40, message="Ctrl+E retry failed, trying slow window rebind...")
                            try:
                                self.get_window(prefer="pre_export")
                                log_status("configuring", 40, message="Bound to pre_export window")
                            except Exception:
                                log_status("configuring", 40, message="Could not rebind, continuing with current handle")
                    else:
                        log_status("configuring", 40, message="Export dialog confirmed visible, proceeding...")
                    log_status("configuring", 40, message="Reading export path...")
                    original_path = self.get_original_export_path()
                    log_status("configuring", 40, message=f"Export path ready: {'found' if original_path else 'empty'}")
                    self.set_resolution(resolution)
                    self.set_framerate(framerate)
                    log_status("exporting", 50, step=i)
                    self.click_final_export()
                    # Once we've clicked Export, move straight into the render-wait flow.
                    # wait_for_completion() already knows how to retry Export once if the
                    # settings dialog is still visible, so we should not bounce back into
                    # CONFIGURING again on the next loop.
                    time.sleep(2)
                    self.app_status = "pre_export"
                    self.app_sub_status = "exporting"
                    continue

                elif self.app_sub_status == "exporting":
                    log_status("exporting", 60, step=i)
                    completion_reason = self.wait_for_completion(timeout)
                    self.app_status = "pre_export"
                    self.app_sub_status = "export_succeed"
                    log_status("finishing", 95, step=i)
                    self.return_to_home(completion_reason=completion_reason)
                    break

                elif self.app_sub_status == "export_succeed":
                    log_status("finishing", 95, step=i)
                    self.return_to_home()
                    break

        # Move file if output_path specified
        if output_path and original_path:
            try:
                os.makedirs(os.path.dirname(output_path), exist_ok=True)
                shutil.move(original_path, output_path)
                log_status("completed", 100, output_path=output_path)
            except Exception as e:
                log_status("completed", 100, output_path=original_path, move_error=str(e))
        else:
            log_status("completed", 100, output_path=original_path or "")


def main():
    parser = argparse.ArgumentParser(description="Aura Export Controller")
    parser.add_argument("--draft", required=True, help="Draft name to export")
    parser.add_argument("--rank", type=int, default=0, help="Fallback rank in the draft list")
    parser.add_argument("--output", default=None, help="Output file path")
    parser.add_argument("--app", default="jianying", choices=["jianying", "capcut"], help="App type")
    parser.add_argument("--resolution", default=None, help="Resolution: 8K/4K/2K/1080P/720P/480P")
    parser.add_argument("--framerate", default=None, help="Framerate: 24fps/25fps/30fps/50fps/60fps")
    parser.add_argument("--timeout", type=int, default=1200, help="Export timeout in seconds")
    args = parser.parse_args()

    try:
        controller = ExportController(app_type=args.app)
        controller.export_draft(
            draft_name=args.draft,
            draft_rank=args.rank,
            output_path=args.output,
            resolution=args.resolution,
            framerate=args.framerate,
            timeout=args.timeout
        )
    except Exception as e:
        log_status("error", 0, message=str(e))
        sys.exit(1)


if __name__ == "__main__":
    main()
