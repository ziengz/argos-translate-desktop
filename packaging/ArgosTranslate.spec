# -*- mode: python ; coding: utf-8 -*-
"""PyInstaller spec for the customized Argos Translate Windows GUI."""

import sys
from pathlib import Path
from PyInstaller.utils.hooks import collect_all

ROOT = Path(SPECPATH).resolve().parent
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

datas = []
binaries = []
hiddenimports = []

for pkg in (
    "argostranslate",
    "argostranslategui",
    "ctranslate2",
    "sentencepiece",
    "sacremoses",
    "minisbd",
    "piper_tts",
    "onnxruntime",
):
    try:
        tmp_ret = collect_all(pkg)
        datas += tmp_ret[0]
        binaries += tmp_ret[1]
        hiddenimports += tmp_ret[2]
    except Exception as exc:  # pragma: no cover - build-time diagnostic
        print(f"collect_all({pkg!r}) skipped: {exc}")

# Make sure the native mouse helper and the app icon are always present.
datas.append(
    (str(ROOT / "argostranslategui" / "bin" / "argos_mouse_hook.exe"),
     "argostranslategui/bin")
)
datas.append(
    (str(ROOT / "argostranslategui" / "img" / "icon.png"),
     "argostranslategui/img")
)

hiddenimports += [
    "winsound",
    "pythoncom",
    "win32com.client",
    "win32clipboard",
    "win32api",
    "win32con",
    "win32gui",
    "win32process",
    "piper_tts",
    "piper_tts.config",
    "piper_tts.voice",
    "piper_tts.phonemize_espeak",
    "piper_tts.phonemize_chinese",
]

a = Analysis(
    [str(ROOT / "packaging" / "exe_launcher.py")],
    pathex=[str(ROOT)],
    binaries=binaries,
    datas=datas,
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
    a.binaries,
    a.datas,
    [],
    name="ArgosTranslate",
    debug=False,
    bootloader_ignore_signals=False,
    strip=False,
    upx=True,
    upx_exclude=[],
    runtime_tmpdir=None,
    console=False,
    disable_windowed_traceback=False,
    argv_emulation=False,
    target_arch=None,
    codesign_identity=None,
    entitlements_file=None,
    icon=str(ROOT / "packaging" / "icon.ico"),
)