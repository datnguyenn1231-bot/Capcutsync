# -*- mode: python ; coding: utf-8 -*-

from pathlib import Path

import uiautomation
from PyInstaller.utils.hooks import collect_submodules

project_dir = "."
uiautomation_bin = Path(uiautomation.__file__).resolve().parent / "bin"
binaries = []

for dll_name in ("UIAutomationClient_VC140_X64.dll", "UIAutomationClient_VC140_X86.dll"):
    dll_path = uiautomation_bin / dll_name
    if dll_path.exists():
        binaries.append((str(dll_path), "."))

hiddenimports = sorted(
    set(collect_submodules("PIL"))
    | set(collect_submodules("pyautogui"))
    | {
        "mouseinfo",
        "pygetwindow",
        "pyrect",
        "pyscreeze",
        "pytweening",
        "uiautomation",
        "winocr",
    }
)

a = Analysis(
    ["export_controller.py"],
    pathex=[project_dir],
    binaries=binaries,
    datas=[],
    hiddenimports=hiddenimports,
    hookspath=[],
    hooksconfig={},
    runtime_hooks=[],
    excludes=[],
    noarchive=False,
    optimize=0,
)
pyz = PYZ(a.pure)

exe = EXE(
    pyz,
    a.scripts,
    [],
    exclude_binaries=True,
    name="export_controller",
    debug=False,
    bootloader_ignore_signals=False,
    strip=False,
    upx=False,
    console=False,
    disable_windowed_traceback=False,
    argv_emulation=False,
    target_arch=None,
    codesign_identity=None,
    entitlements_file=None,
)

coll = COLLECT(
    exe,
    a.binaries,
    a.zipfiles,
    a.datas,
    strip=False,
    upx=False,
    upx_exclude=[],
    name="export_controller",
)
