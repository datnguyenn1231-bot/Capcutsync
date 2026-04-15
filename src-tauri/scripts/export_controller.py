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
    if missing:
        log_status("error", 0, message=f"Missing dependencies: {', '.join(missing)}. Install with: pip install {' '.join(missing)}")
        sys.exit(1)

# Only import after check
check_dependencies()
import uiautomation as uia
import pyautogui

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

class ExportController:
    def __init__(self, app_type="jianying"):
        self.config = WINDOW_CONFIGS.get(app_type, WINDOW_CONFIGS["jianying"])
        self.app = None
        self.app_status = "unknown"
        self.app_sub_status = "none"
        self.get_window()

    def get_window(self):
        """Find the app window and set status"""
        if self.app and self.app.Exists(0):
            try: self.app.SetTopmost(False)
            except: pass

        window_name = self.config["window_name"]
        
        def window_cmp(control, depth):
            if control.Name != window_name:
                return False
            cn = control.ClassName.lower()
            if self.config["home_class"] in cn:
                self.app_status = "home"
                return True
            if self.config["main_class"] in cn:
                self.app_status = "edit"
                return True
            return False

        self.app = uia.WindowControl(searchDepth=1, Compare=window_cmp)
        if not self.app.Exists(0):
            raise RuntimeError(f"Window '{window_name}' not found. Make sure the app is open.")

        # Check for export window
        export_win = self.app.WindowControl(searchDepth=1, Name=self.config["export_window_name"])
        if export_win.Exists(0):
            self.app = export_win
            self.app_status = "pre_export"

        self._init_sub_status()
        self.app.SetActive()
        try: self.app.SetTopmost()
        except: pass

    def _init_sub_status(self):
        if self.app_status == "pre_export":
            self.app_sub_status = "exporting"
            ok_btn = self.app.TextControl(searchDepth=2, Compare=desc_matcher("ExportOkBtn", exact=True))
            if ok_btn.Exists(0):
                self.app_sub_status = "export_start"
                return
            close_btn = self.app.TextControl(searchDepth=2, Compare=desc_matcher("ExportSucceedCloseBtn"))
            if close_btn.Exists(0):
                self.app_sub_status = "export_succeed"
                return
        else:
            self.app_sub_status = "none"

    def _ensure_focus(self):
        self.app.SetActive()
        time.sleep(0.5)
        try: self.app.SetTopmost()
        except: pass
        time.sleep(0.5)
        try: self.app.SetFocus()
        except: pass
        time.sleep(0.5)

    def find_and_click_draft(self, draft_name: str, max_retries=5, retry_interval=5.0):
        last_err = None
        for attempt in range(max_retries):
            try:
                text_ctrl = self.app.TextControl(
                    searchDepth=2,
                    Compare=desc_matcher(f"HomePageDraftTitle:{draft_name}", exact=True)
                )
                if not text_ctrl.Exists(0):
                    raise RuntimeError(f"Draft '{draft_name}' not found")
                parent = text_ctrl.GetParentControl()
                if parent:
                    parent.Click(simulateMove=False)
                time.sleep(10)
                self.get_window()
                return
            except Exception as e:
                last_err = e
                if attempt < max_retries - 1:
                    log_status("retrying", 15, message=f"Retry {attempt+1}: {e}")
                    time.sleep(retry_interval)
        raise last_err

    def click_export_button(self):
        btn = self.app.TextControl(searchDepth=2, Compare=desc_matcher("MainWindowTitleBarExportBtn"))
        if not btn.Exists(0):
            raise RuntimeError("Export button not found in edit window")
        btn.Click(simulateMove=False)
        time.sleep(10)
        self.get_window()

    def get_original_export_path(self):
        sib = self.app.TextControl(searchDepth=2, Compare=desc_matcher("ExportPath"))
        if not sib.Exists(0):
            raise RuntimeError("Export path control not found")
        path_ctrl = sib.GetSiblingControl(lambda ctrl: True)
        if path_ctrl:
            return path_ctrl.GetPropertyValue(30159)
        return ""

    def set_resolution(self, resolution):
        if not resolution:
            return
        group = self.app.GroupControl(searchDepth=1, Compare=class_name_matcher("PanelSettingsGroup_QMLTYPE"))
        if not group.Exists(0):
            return
        res_btn = group.TextControl(searchDepth=2, Compare=desc_matcher("ExportSharpnessInput"))
        if not res_btn.Exists(0.5):
            return
        res_btn.Click(simulateMove=False)
        time.sleep(0.5)
        item = self.app.TextControl(searchDepth=2, Compare=desc_matcher(resolution))
        if item.Exists(0.5):
            item.Click(simulateMove=False)
        time.sleep(0.5)

    def set_framerate(self, framerate):
        if not framerate:
            return
        group = self.app.GroupControl(searchDepth=1, Compare=class_name_matcher("PanelSettingsGroup_QMLTYPE"))
        if not group.Exists(0):
            return
        fr_btn = group.TextControl(searchDepth=2, Compare=desc_matcher("FrameRateInput"))
        if not fr_btn.Exists(0.5):
            return
        fr_btn.Click(simulateMove=False)
        time.sleep(0.5)
        item = self.app.TextControl(searchDepth=2, Compare=desc_matcher(framerate))
        if item.Exists(0.5):
            item.Click(simulateMove=False)
        time.sleep(0.5)

    def click_final_export(self):
        btn = self.app.TextControl(searchDepth=2, Compare=desc_matcher("ExportOkBtn", exact=True))
        if not btn.Exists(0):
            raise RuntimeError("Final export button not found")
        btn.Click(simulateMove=False)
        time.sleep(5)

    def wait_for_completion(self, timeout):
        continue_clicks = 0
        start = time.time()
        while True:
            self.get_window()
            if self.app_status != "pre_export":
                break
            close_btn = self.app.TextControl(searchDepth=2, Compare=desc_matcher("ExportSucceedCloseBtn"))
            if close_btn.Exists(0):
                break
            elapsed = time.time() - start
            if elapsed > timeout:
                raise RuntimeError(f"Export timed out after {timeout}s")
            # Handle popup dialogs
            if continue_clicks < 20:
                try:
                    pyautogui.click(x=996, y=597, button="left")
                except: pass
                continue_clicks += 1
            progress = min(95, int(60 + (elapsed / timeout) * 35))
            log_status("exporting", progress, eta_seconds=int(timeout - elapsed))
            time.sleep(2)

    def switch_to_home(self):
        for _ in range(8):
            if self.app_status == "home":
                return
            if self.app_status == "pre_export" and self.app_sub_status == "export_succeed":
                btn = self.app.TextControl(searchDepth=2, Compare=desc_matcher("ExportSucceedCloseBtn"))
                if btn.Exists(0):
                    btn.Click(simulateMove=False)
                    time.sleep(2)
                    self.get_window()
            elif self.app_status == "edit":
                close = self.app.GroupControl(searchDepth=1, ClassName="TitleBarButton", foundIndex=3)
                if close.Exists(0):
                    close.Click(simulateMove=False)
                time.sleep(2)
                self.get_window()

    def export_draft(self, draft_name, output_path=None, resolution=None, framerate=None, timeout=1200):
        log_status("starting", 5, draft_name=draft_name)

        self.get_window()
        self.switch_to_home()
        original_path = None

        for i in range(16):
            self._ensure_focus()

            if self.app_status == "home":
                log_status("finding_draft", 10, step=i)
                self.find_and_click_draft(draft_name)

            elif self.app_status == "edit":
                log_status("clicking_export", 30, step=i)
                self.click_export_button()

            elif self.app_status == "pre_export":
                if self.app_sub_status == "export_start":
                    log_status("configuring", 40, step=i)
                    original_path = self.get_original_export_path()
                    self.set_resolution(resolution)
                    self.set_framerate(framerate)
                    log_status("exporting", 50, step=i)
                    self.click_final_export()
                    self.get_window()

                elif self.app_sub_status == "exporting":
                    log_status("exporting", 60, step=i)
                    self.wait_for_completion(timeout)

                elif self.app_sub_status == "export_succeed":
                    log_status("finishing", 95, step=i)
                    self.switch_to_home()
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
