import ctypes
import html
import json
import os
import sys
import threading
import time
from datetime import datetime
from enum import Enum
from functools import partial
from pathlib import Path

# Ensure onnxruntime finds its bundled DLLs even when the process is started
# from shells whose PATH contains other Python runtimes.  Keep the returned
# cookie alive for the lifetime of the process.
_ORT_DLL_HANDLE = None
try:
    _pkg_parent = Path(__file__).resolve().parent.parent
    _ort_candidates = [
        _pkg_parent / "onnxruntime" / "capi",
        Path(sys.prefix) / "Lib" / "site-packages" / "onnxruntime" / "capi",
        Path(sys.executable).resolve().parent.parent
        / "Lib" / "site-packages" / "onnxruntime" / "capi",
    ]
    for _ort_capi in _ort_candidates:
        if _ort_capi.is_dir() and (_ort_capi / "onnxruntime_pybind11_state.pyd").exists():
            _ORT_DLL_HANDLE = os.add_dll_directory(str(_ort_capi))
            break
except Exception:
    pass

from argostranslate import package, settings, translate, utils
from argostranslate.utils import error, info
from PyQt5.QtCore import *
from PyQt5.QtGui import *
from PyQt5.QtWidgets import *

from .dict_lookup import lookup_dictionary
from .mouse_hook import GlobalMouseHook
from .speech import SpeechEngine

# ---------------------------------------------------------------------------
# 外观配色（暖米色 + 陶土橙，参考主流翻译工具布局）
# ---------------------------------------------------------------------------
BG_COLOR = "#F6F0E7"        # 窗口背景
CARD_COLOR = "#FFFCF8"      # 卡片 / 输入框背景
BORDER_COLOR = "#EFE5D8"    # 卡片边框
SOFT_COLOR = "#F5EFE6"      # 胶囊 / 浅色按钮背景
SOFT_HOVER = "#EFE3D4"
TEXT_COLOR = "#3D3128"      # 主文字
MUTED_COLOR = "#8C7A6B"     # 次要文字
ACCENT_COLOR = "#D2643C"    # 强调色（陶土橙）
ACCENT_DARK = "#B54E2A"

APP_STYLESHEET = f"""
QWidget {{
    color: {TEXT_COLOR};
    font-family: "Microsoft YaHei UI", "Segoe UI", "PingFang SC", sans-serif;
    font-size: 13px;
}}
QMainWindow, QWidget#root {{
    background-color: {BG_COLOR};
}}
QFrame#card {{
    background-color: {CARD_COLOR};
    border: 1px solid {BORDER_COLOR};
    border-radius: 18px;
}}
QFrame#panelCard {{
    background-color: {CARD_COLOR};
    border: 1px solid {BORDER_COLOR};
    border-radius: 16px;
}}
QLabel#logoBadge {{
    background-color: {ACCENT_COLOR};
    color: #FFFFFF;
    font-size: 22px;
    font-weight: 700;
    border-radius: 12px;
}}
QLabel#title {{
    font-size: 22px;
    font-weight: 700;
    color: {TEXT_COLOR};
}}
QLabel#subtitle {{
    font-size: 12px;
    color: {MUTED_COLOR};
}}
QLabel#cardTitle {{
    font-size: 14px;
    font-weight: 600;
    color: #4A3D33;
}}
QLabel#fieldLabel {{
    font-size: 12px;
    font-weight: 600;
    color: {MUTED_COLOR};
}}
QLabel#counterLabel {{
    font-size: 12px;
    color: #B3A392;
}}
QLabel#dictWord {{
    color: {ACCENT_COLOR};
    font-size: 26px;
    font-weight: 700;
}}
QLabel#dictPhonetic {{
    color: {MUTED_COLOR};
    font-size: 12px;
}}
QLabel#dictStatus {{
    color: {MUTED_COLOR};
    font-size: 13px;
}}
QLabel#tipText {{
    color: {MUTED_COLOR};
    font-size: 12px;
}}
QTextEdit#sourceEdit, QTextEdit#targetEdit {{
    background-color: {CARD_COLOR};
    border: none;
    font-size: 17px;
    color: {TEXT_COLOR};
    padding: 2px 2px;
    selection-background-color: #F0D2BF;
    selection-color: {TEXT_COLOR};
}}
QPushButton {{
    background-color: {CARD_COLOR};
    border: 1px solid #E3D5C4;
    border-radius: 8px;
    padding: 6px 12px;
    color: {TEXT_COLOR};
}}
QPushButton:hover {{
    border-color: {ACCENT_COLOR};
    background-color: #FFF9F2;
}}
QPushButton:pressed {{
    background-color: #F0E2D3;
}}
QPushButton#langPill {{
    background-color: {SOFT_COLOR};
    border: none;
    border-radius: 17px;
    padding: 8px 18px;
    font-size: 14px;
    color: #4A3D33;
}}
QPushButton#langPill:hover {{
    background-color: {SOFT_HOVER};
}}
QPushButton#swapButton {{
    background-color: transparent;
    border: none;
    border-radius: 17px;
    min-width: 34px;
    max-width: 34px;
    min-height: 34px;
    max-height: 34px;
    padding: 0px;
    font-size: 17px;
    color: #8C7A6B;
}}
QPushButton#swapButton:hover {{
    background-color: {SOFT_COLOR};
    color: {ACCENT_COLOR};
}}
QPushButton#iconButton {{
    background-color: {SOFT_COLOR};
    border: none;
    border-radius: 16px;
    min-width: 32px;
    max-width: 32px;
    min-height: 32px;
    max-height: 32px;
    padding: 0px;
    font-size: 14px;
    color: #6B5848;
}}
QPushButton#iconButton:hover {{
    background-color: {SOFT_HOVER};
}}
QPushButton#pillButton {{
    background-color: {SOFT_COLOR};
    border: none;
    border-radius: 16px;
    padding: 7px 18px;
    font-size: 13px;
    color: #5B4A3D;
}}
QPushButton#pillButton:hover {{
    background-color: {SOFT_HOVER};
}}
QPushButton#ghostButton {{
    background-color: transparent;
    border: 1px solid #E3D5C4;
    border-radius: 10px;
    padding: 7px 16px;
    color: #6B5848;
    font-size: 12px;
}}
QPushButton#ghostButton:hover {{
    background-color: #EFE5D8;
    border-color: #D6C3AE;
}}
QPushButton#linkButton {{
    background-color: transparent;
    border: none;
    color: {ACCENT_COLOR};
    font-size: 12px;
    padding: 4px 8px;
}}
QPushButton#linkButton:hover {{
    color: {ACCENT_DARK};
}}
QPushButton#historyChip {{
    background-color: #F4EBDD;
    border: 1px solid #EADCC9;
    border-radius: 15px;
    padding: 7px 14px;
    font-size: 13px;
    color: #4A3D33;
}}
QPushButton#historyChip:hover {{
    background-color: {SOFT_HOVER};
    color: {ACCENT_DARK};
}}
QPushButton#quickLang {{
    background-color: transparent;
    border: none;
    padding: 4px 8px;
    font-size: 14px;
    color: #5B4A3D;
}}
QPushButton#quickLang:hover {{
    color: {ACCENT_COLOR};
}}
QPushButton#quickLangActive {{
    background-color: transparent;
    border: none;
    padding: 4px 8px;
    font-size: 14px;
    font-weight: 700;
    color: {ACCENT_COLOR};
}}
QPushButton#langItem {{
    background-color: transparent;
    border: none;
    padding: 4px 6px;
    font-size: 14px;
    color: #5B4A3D;
}}
QPushButton#langItem:hover {{
    color: {ACCENT_COLOR};
}}
QPushButton#langItemActive {{
    background-color: transparent;
    border: none;
    padding: 4px 6px;
    font-size: 14px;
    font-weight: 700;
    color: {ACCENT_COLOR};
}}
QLabel#langLetter {{
    color: #A89786;
    font-size: 13px;
}}
QLineEdit#langSearch {{
    background-color: {SOFT_COLOR};
    border: none;
    border-radius: 10px;
    padding: 8px 12px;
    font-size: 13px;
    color: {TEXT_COLOR};
    selection-background-color: #F0D2BF;
}}
QFrame#langPopupCard {{
    background-color: {CARD_COLOR};
    border: 1px solid #E8DCCB;
    border-radius: 14px;
}}
QFrame#hDivider {{
    background-color: {BORDER_COLOR};
    max-height: 1px;
    min-height: 1px;
    border: none;
}}
QFrame#vDivider {{
    background-color: {BORDER_COLOR};
    max-width: 1px;
    min-width: 1px;
    border: none;
}}
QFrame#popupCard {{
    background-color: {CARD_COLOR};
    border: 1px solid #E8DCCB;
    border-radius: 16px;
}}
QFrame#popupDictBox {{
    background-color: #FBF6EE;
    border: none;
    border-radius: 10px;
}}
QLabel#popupWord {{
    font-size: 21px;
    font-weight: 700;
    color: {TEXT_COLOR};
}}
QLabel#popupPhonetic {{
    font-size: 12px;
    color: {MUTED_COLOR};
}}
QLabel#popupTranslation {{
    font-size: 18px;
    color: {TEXT_COLOR};
}}
QLabel#popupEntry {{
    font-size: 12px;
    color: #5B4A3D;
}}
QStackedWidget#infoStack {{
    background: transparent;
    border: none;
}}
QScrollArea {{
    background: transparent;
    border: none;
}}
QScrollArea > QWidget > QWidget {{
    background: transparent;
}}
QScrollBar:vertical {{
    background: transparent;
    width: 8px;
    margin: 2px;
}}
QScrollBar::handle:vertical {{
    background: #DCCBBB;
    border-radius: 4px;
    min-height: 30px;
}}
QScrollBar::handle:vertical:hover {{
    background: #C9B29D;
}}
QScrollBar::add-line:vertical, QScrollBar::sub-line:vertical {{
    height: 0px;
}}
QScrollBar::add-page:vertical, QScrollBar::sub-page:vertical {{
    background: transparent;
}}
QTableWidget {{
    background-color: {CARD_COLOR};
    border: 1px solid {BORDER_COLOR};
    border-radius: 10px;
    gridline-color: #EFE5D8;
    selection-background-color: #F0E2D3;
    selection-color: {TEXT_COLOR};
}}
QHeaderView::section {{
    background-color: #F0E7DB;
    border: none;
    padding: 8px;
    font-weight: 600;
    color: #6B5848;
}}
QMessageBox {{
    background-color: {BG_COLOR};
}}
"""

# Bigger, easier-to-read typography and styles for the refreshed UI
APP_STYLESHEET += f"""
QWidget {{
    font-family: "Microsoft YaHei UI", "Microsoft YaHei", "Segoe UI", sans-serif;
    font-size: 15px;
}}
QMainWindow, QWidget#root, QWidget#dialogRoot {{
    background-color: {BG_COLOR};
}}
QWidget#dragHeader {{
    background: transparent;
}}
QLabel#logoBadge {{
    font-size: 30px;
    border-radius: 14px;
}}
QLabel#title {{
    font-size: 27px;
}}
QLabel#subtitle {{
    font-size: 14px;
}}
QLabel#cardTitle {{
    font-size: 17px;
}}
QLabel#fieldLabel {{
    font-size: 14px;
}}
QLabel#counterLabel {{
    font-size: 14px;
}}
QLabel#dictWord {{
    font-size: 30px;
}}
QLabel#dictPhonetic {{
    font-size: 15px;
}}
QLabel#dictStatus {{
    font-size: 15px;
}}
QLabel#tipText {{
    font-size: 14px;
}}
QTextEdit#sourceEdit, QTextEdit#targetEdit {{
    font-size: 20px;
}}
QPushButton {{
    font-size: 14px;
    padding: 8px 14px;
}}
QPushButton#langPill {{
    border-radius: 20px;
    padding: 9px 22px;
    font-size: 16px;
}}
QPushButton#swapButton {{
    border-radius: 19px;
    min-width: 38px;
    max-width: 38px;
    min-height: 38px;
    max-height: 38px;
    font-size: 19px;
}}
QPushButton#iconButton {{
    border-radius: 19px;
    min-width: 38px;
    max-width: 38px;
    min-height: 38px;
    max-height: 38px;
    font-size: 16px;
}}
QPushButton#pillButton {{
    border-radius: 18px;
    padding: 8px 22px;
    font-size: 15px;
}}
QPushButton#ghostButton {{
    border-radius: 10px;
    padding: 9px 18px;
    font-size: 15px;
}}
QPushButton#linkButton {{
    font-size: 14px;
    padding: 4px 8px;
}}
QPushButton#historyChip {{
    border-radius: 18px;
    padding: 8px 18px;
    font-size: 15px;
}}
QPushButton#quickLang, QPushButton#quickLangActive {{
    padding: 6px 10px;
    font-size: 16px;
}}
QPushButton#langItem, QPushButton#langItemActive {{
    padding: 6px 10px;
    font-size: 16px;
}}
QLabel#langLetter {{
    font-size: 15px;
}}
QLineEdit#langSearch {{
    border-radius: 11px;
    padding: 10px 14px;
    font-size: 15px;
}}
QFrame#langPopupCard {{
    border-radius: 16px;
}}
QFrame#langPopupWindow {{
    background-color: {CARD_COLOR};
    border: 1px solid #E8DCCB;
}}
QCheckBox {{
    font-size: 16px;
    color: {TEXT_COLOR};
    spacing: 10px;
}}
QCheckBox::indicator {{
    width: 22px;
    height: 22px;
    border-radius: 6px;
    border: 1px solid #D8C6B2;
    background-color: {CARD_COLOR};
}}
QCheckBox::indicator:checked {{
    background-color: {ACCENT_COLOR};
    border-color: {ACCENT_COLOR};
}}
QFrame#popupCard {{
    border-radius: 14px;
}}
QFrame#popupDictBox {{
    border-radius: 12px;
}}
QLabel#popupWord {{
    font-size: 24px;
}}
QLabel#popupPhonetic {{
    font-size: 14px;
}}
QLabel#popupTranslation {{
    font-size: 21px;
}}
QLabel#popupEntry {{
    font-size: 14px;
}}
QLabel#clickableEntry {{
    font-size: 15px;
    color: #4A3D33;
    padding: 5px 7px;
}}
QLabel#clickableEntry:hover {{
    background-color: #F3E7D9;
    border-radius: 8px;
}}
QLabel#clickablePopupEntry {{
    font-size: 14px;
    color: #5B4A3D;
    padding: 2px 4px;
}}
QLabel#clickablePopupEntry:hover {{
    background-color: #F1E2D2;
    border-radius: 6px;
}}
QWidget#translatePopup {{
    background-color: {CARD_COLOR};
}}
QWidget#popupHeader {{
    background-color: transparent;
}}
QPushButton#popupPinButton {{
    background-color: transparent;
    border: none;
    border-radius: 13px;
    min-width: 28px;
    max-width: 28px;
    min-height: 28px;
    max-height: 28px;
    padding: 0px;
}}
QPushButton#popupPinButton:hover {{
    background-color: #F2E4D8;
}}
QPushButton#popupPinButton:checked {{
    background-color: #F8E2D5;
}}
QPushButton#popupCloseButton {{
    background-color: transparent;
    border: none;
    border-radius: 13px;
    min-width: 26px;
    max-width: 26px;
    min-height: 26px;
    max-height: 26px;
    padding: 0px;
    font-size: 15px;
    color: #8C7A6B;
}}
QPushButton#popupCloseButton:hover {{
    background-color: #F2E4D8;
    color: {TEXT_COLOR};
}}
QPushButton#popupActionButton {{
    background-color: {SOFT_COLOR};
    border: 1px solid #E6D8C7;
    border-radius: 19px;
    min-height: 38px;
    max-height: 38px;
    padding: 6px 15px;
    font-size: 14px;
    color: #5B4A3D;
}}
QPushButton#popupActionButton:hover {{
    background-color: {SOFT_HOVER};
    border-color: #D9C6B1;
}}
QPushButton#popupActionButton:pressed {{
    background-color: #E8D8C6;
}}
QPushButton#windowButton {{
    background-color: transparent;
    border: none;
    border-radius: 8px;
    min-width: 38px;
    max-width: 38px;
    min-height: 34px;
    max-height: 34px;
    padding: 0px;
    font-size: 16px;
    color: #6B5848;
}}
QPushButton#windowButton:hover {{
    background-color: {SOFT_COLOR};
    color: {TEXT_COLOR};
}}
QPushButton#windowCloseButton {{
    background-color: transparent;
    border: none;
    border-radius: 8px;
    min-width: 38px;
    max-width: 38px;
    min-height: 34px;
    max-height: 34px;
    padding: 0px;
    font-size: 17px;
    color: #6B5848;
}}
QPushButton#windowCloseButton:hover {{
    background-color: #E5484D;
    color: #FFFFFF;
}}
QPushButton#primaryButton {{
    background-color: {ACCENT_COLOR};
    border: none;
    border-radius: 10px;
    padding: 10px 22px;
    font-size: 15px;
    font-weight: 600;
    color: #FFFFFF;
}}
QPushButton#primaryButton:hover {{
    background-color: {ACCENT_DARK};
    color: #FFFFFF;
}}
QPushButton#primaryButton:disabled {{
    background-color: #E7B9A7;
    color: #FFFFFF;
}}
QPushButton#dangerButton {{
    background-color: #FBECE7;
    border: 1px solid #F1D3C7;
    border-radius: 10px;
    padding: 7px 16px;
    font-size: 14px;
    color: {ACCENT_DARK};
}}
QPushButton#dangerButton:hover {{
    background-color: #F6DBD1;
    border-color: #E8BDAE;
}}
QPushButton#tableActionButton {{
    background-color: {SOFT_COLOR};
    border: 1px solid #EADCC9;
    border-radius: 9px;
    padding: 6px 14px;
    font-size: 14px;
    color: #5B4A3D;
}}
QPushButton#tableActionButton:hover {{
    background-color: {SOFT_HOVER};
    border-color: #D8C3AC;
}}
QPushButton#installButton {{
    background-color: {ACCENT_COLOR};
    border: none;
    border-radius: 9px;
    padding: 7px 18px;
    font-size: 14px;
    font-weight: 600;
    color: #FFFFFF;
}}
QPushButton#installButton:hover {{
    background-color: {ACCENT_DARK};
}}
QPushButton#installButton:disabled {{
    background-color: #D9C6B7;
    color: #FFFFFF;
}}
QWidget#dialogRoot {{
    background-color: {BG_COLOR};
}}
QFrame#dialogCard, QFrame#tableCard {{
    background-color: {CARD_COLOR};
    border: 1px solid {BORDER_COLOR};
    border-radius: 16px;
}}
QLabel#pageTitle {{
    font-size: 25px;
    font-weight: 700;
    color: {TEXT_COLOR};
}}
QLabel#pageSubtitle {{
    font-size: 14px;
    color: {MUTED_COLOR};
}}
QLabel#sectionTitle {{
    font-size: 17px;
    font-weight: 600;
    color: #4A3D33;
}}
QLabel#loadingLabel {{
    font-size: 16px;
    color: {MUTED_COLOR};
}}
QLabel#errorText {{
    font-size: 15px;
    color: {ACCENT_DARK};
}}
QLabel#installedBadge {{
    font-size: 14px;
    font-weight: 600;
    color: #4F8A5B;
}}
QLineEdit#searchEdit {{
    background-color: {CARD_COLOR};
    border: 1px solid #E3D5C4;
    border-radius: 11px;
    padding: 10px 14px;
    font-size: 15px;
    color: {TEXT_COLOR};
    selection-background-color: #F0D2BF;
}}
QLineEdit#searchEdit:focus {{
    border-color: {ACCENT_COLOR};
}}
QTableWidget {{
    background-color: {CARD_COLOR};
    border: none;
    border-radius: 0px;
    gridline-color: #F1E8DC;
    font-size: 14px;
}}
QTableWidget::item {{
    padding: 6px 10px;
    color: {TEXT_COLOR};
}}
QHeaderView::section {{
    background-color: #F4EBDD;
    border: none;
    border-bottom: 1px solid #EADCC9;
    padding: 10px 12px;
    font-size: 14px;
    font-weight: 600;
    color: #6B5848;
}}
"""

# Display names / grouping initials for every language in the Argos index
LANG_DISPLAY = {
    "en": "英语", "zh": "中文", "zt": "中文（繁体）", "ja": "日语", "ko": "韩语",
    "fr": "法语", "de": "德语", "es": "西班牙语", "es_ES": "西班牙语",
    "ru": "俄语", "pt": "葡萄牙语", "pb": "葡萄牙语（巴西）",
    "pt_BR": "巴西葡萄牙语", "it": "意大利语", "ar": "阿拉伯语",
    "az": "阿塞拜疆语", "eu": "巴斯克语", "ca": "加泰罗尼亚语",
    "cs": "捷克语", "da": "丹麦语", "nl": "荷兰语", "eo": "世界语",
    "fi": "芬兰语", "gl": "加利西亚语", "el": "希腊语", "he": "希伯来语",
    "hi": "印地语", "hu": "匈牙利语", "id": "印尼语", "ga": "爱尔兰语",
    "ky": "吉尔吉斯语", "ms": "马来语", "fa": "波斯语", "pl": "波兰语",
    "ro": "罗马尼亚语", "sk": "斯洛伐克语", "sw": "斯瓦希里语",
    "sv": "瑞典语", "th": "泰语", "tr": "土耳其语", "uk": "乌克兰语",
    "ur": "乌尔都语", "vi": "越南语", "nb": "挪威语", "no": "挪威语",
    # Index languages that were previously missing and showed raw codes
    "sq": "阿尔巴尼亚语", "bn": "孟加拉语", "bg": "保加利亚语",
    "et": "爱沙尼亚语", "lv": "拉脱维亚语", "lt": "立陶宛语",
    "sl": "斯洛文尼亚语", "tl": "他加禄语",
}

# English language names as returned by Argos package metadata -> Chinese
LANG_NAME_TO_ZH = {
    "albanian": "阿尔巴尼亚语", "arabic": "阿拉伯语",
    "azerbaijani": "阿塞拜疆语", "basque": "巴斯克语",
    "bengali": "孟加拉语", "bulgarian": "保加利亚语",
    "catalan": "加泰罗尼亚语", "chinese": "中文",
    "chinese (traditional)": "中文（繁体）", "czech": "捷克语",
    "danish": "丹麦语", "dutch": "荷兰语", "english": "英语",
    "esperanto": "世界语", "estonian": "爱沙尼亚语", "finnish": "芬兰语",
    "french": "法语", "galician": "加利西亚语", "german": "德语",
    "greek": "希腊语", "hebrew": "希伯来语", "hindi": "印地语",
    "hungarian": "匈牙利语", "indonesian": "印尼语", "irish": "爱尔兰语",
    "italian": "意大利语", "japanese": "日语", "korean": "韩语",
    "kyrgyz": "吉尔吉斯语", "latvian": "拉脱维亚语",
    "lithuanian": "立陶宛语", "malay": "马来语", "norwegian": "挪威语",
    "persian": "波斯语", "polish": "波兰语", "portuguese": "葡萄牙语",
    "portuguese (brazil)": "葡萄牙语（巴西）", "romanian": "罗马尼亚语",
    "russian": "俄语", "slovak": "斯洛伐克语", "slovenian": "斯洛文尼亚语",
    "spanish": "西班牙语", "swahili": "斯瓦希里语", "swedish": "瑞典语",
    "tagalog": "他加禄语", "thai": "泰语", "turkish": "土耳其语",
    "ukrainian": "乌克兰语", "urdu": "乌尔都语", "vietnamese": "越南语",
}

LANG_INITIAL = {
    "中文": "Z", "中文（繁体）": "Z", "英语": "Y", "日语": "R", "韩语": "H",
    "法语": "F", "德语": "D", "西班牙语": "X", "俄语": "E",
    "葡萄牙语": "P", "葡萄牙语（巴西）": "P", "巴西葡萄牙语": "B",
    "意大利语": "Y", "阿拉伯语": "A", "泰语": "T", "越南语": "Y",
    "印尼语": "Y", "荷兰语": "H", "波兰语": "B", "土耳其语": "T",
    "瑞典语": "R", "希伯来语": "X", "希腊语": "X", "捷克语": "J",
    "芬兰语": "F", "丹麦语": "D", "挪威语": "N", "匈牙利语": "X",
    "乌克兰语": "W", "罗马尼亚语": "L", "马来语": "M", "印地语": "Y",
    "加泰罗尼亚语": "J", "巴斯克语": "B", "加利西亚语": "J",
    "斯洛伐克语": "S", "斯瓦希里语": "S", "阿塞拜疆语": "A",
    "吉尔吉斯语": "J", "爱尔兰语": "A", "世界语": "S", "波斯语": "B",
    "乌尔都语": "W", "阿尔巴尼亚语": "A", "孟加拉语": "M",
    "保加利亚语": "B", "爱沙尼亚语": "A", "拉脱维亚语": "L",
    "立陶宛语": "L", "斯洛文尼亚语": "S", "他加禄语": "T",
}
LANG_QUICK_ORDER = ["zh", "en", "ja", "ko", "fr", "de", "es", "ru"]

# Cache of local Argos package index entries so package pages open instantly.
_AVAILABLE_PACKAGES_CACHE = None


def lang_display_code(code, fallback_name=""):
    """Map a language code (or English metadata name) to a Chinese name."""
    raw_code = (code or "").strip()
    norm = raw_code.replace("-", "_")
    if norm in LANG_DISPLAY:
        return LANG_DISPLAY[norm]
    if norm.lower() in LANG_NAME_TO_ZH:
        return LANG_NAME_TO_ZH[norm.lower()]
    if "_" in norm:
        base = norm.split("_", 1)[0]
        if base in LANG_DISPLAY:
            return LANG_DISPLAY[base]
        if base.lower() in LANG_NAME_TO_ZH:
            return LANG_NAME_TO_ZH[base.lower()]
    if norm.lower().startswith("zh"):
        return "中文（繁体）" if ("tw" in norm.lower() or "hant" in norm.lower()) else "中文"
    name = (fallback_name or "").strip()
    if name and name.lower() in LANG_NAME_TO_ZH:
        return LANG_NAME_TO_ZH[name.lower()]
    if name and name.lower() != norm.lower():
        return name
    return "未知语言"


def lang_display(language):
    code = getattr(language, "code", "")
    name = getattr(language, "name", "")
    return lang_display_code(code, name)


def detect_language_code(text):
    """Lightweight offline script-based language detection (no models/CPU cost)."""
    text = text or ""
    han = kana = hangul = cyrillic = arabic = hebrew = thai = devanagari = greek = latin = 0
    for ch in text:
        o = ord(ch)
        if 0x3040 <= o <= 0x30FF:
            kana += 1
        elif 0x4E00 <= o <= 0x9FFF or 0x3400 <= o <= 0x4DBF:
            han += 1
        elif 0xAC00 <= o <= 0xD7AF or 0x1100 <= o <= 0x11FF or 0x3130 <= o <= 0x318F:
            hangul += 1
        elif 0x0400 <= o <= 0x04FF:
            cyrillic += 1
        elif 0x0600 <= o <= 0x06FF:
            arabic += 1
        elif 0x0590 <= o <= 0x05FF:
            hebrew += 1
        elif 0x0E00 <= o <= 0x0E7F:
            thai += 1
        elif 0x0900 <= o <= 0x097F:
            devanagari += 1
        elif 0x0370 <= o <= 0x03FF:
            greek += 1
        elif ch.isalpha():
            latin += 1
    if kana:
        return "ja"
    if hangul:
        return "ko"
    if han:
        return "zh"
    if cyrillic:
        return "ru"
    if arabic:
        return "ar"
    if hebrew:
        return "he"
    if thai:
        return "th"
    if devanagari:
        return "hi"
    if greek:
        return "el"
    if latin:
        return "en"
    return None


# ---------------------------------------------------------------------------
# Windows autostart (HKCU Run) helpers
# ---------------------------------------------------------------------------
AUTOSTART_REG_PATH = r"Software\Microsoft\Windows\CurrentVersion\Run"
AUTOSTART_VALUE_NAME = "ArgosTranslateGUI"


def autostart_command():
    if getattr(sys, "frozen", False):
        return f'"{sys.executable}"'
    prefix = Path(sys.prefix)
    pythonw = prefix / "Scripts" / "pythonw.exe"
    if not pythonw.exists():
        exe = Path(sys.executable)
        pythonw = exe.with_name("pythonw.exe") if exe.name.lower() == "python.exe" else exe
    script = prefix / "Scripts" / "argos-translate-gui"
    if script.exists():
        return f'"{pythonw}" "{script}"'
    return f'"{pythonw}" -m argostranslategui.gui'


def is_autostart_enabled():
    try:
        import winreg
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, AUTOSTART_REG_PATH, 0, winreg.KEY_READ) as key:
            value, _ = winreg.QueryValueEx(key, AUTOSTART_VALUE_NAME)
            return bool(str(value).strip())
    except Exception:
        return False


def set_autostart(enabled):
    try:
        import winreg
        with winreg.CreateKeyEx(
            winreg.HKEY_CURRENT_USER, AUTOSTART_REG_PATH, 0, winreg.KEY_SET_VALUE
        ) as key:
            if enabled:
                winreg.SetValueEx(
                    key, AUTOSTART_VALUE_NAME, 0, winreg.REG_SZ, autostart_command()
                )
            else:
                try:
                    winreg.DeleteValue(key, AUTOSTART_VALUE_NAME)
                except FileNotFoundError:
                    pass
        return True
    except Exception:
        return False


def read_local_available_packages(force_refresh=False):
    """Load available packages from local index; only hit network when forced."""
    global _AVAILABLE_PACKAGES_CACHE
    if force_refresh:
        package.update_package_index()
    if force_refresh or _AVAILABLE_PACKAGES_CACHE is None:
        pkgs = [
            p for p in package.get_available_packages()
            if getattr(p, "type", None) != "sbd"
        ]
        pkgs.sort(key=lambda p: (p.from_code, p.to_code, str(p)))
        _AVAILABLE_PACKAGES_CACHE = pkgs
    return list(_AVAILABLE_PACKAGES_CACHE)


def make_speaker_icon(color="#6B5848", size=20):
    pixmap = QPixmap(size, size)
    pixmap.fill(Qt.transparent)
    painter = QPainter(pixmap)
    painter.setRenderHint(QPainter.Antialiasing, True)
    pen = QPen(QColor(color))
    pen.setWidthF(1.6)
    pen.setCapStyle(Qt.RoundCap)
    pen.setJoinStyle(Qt.RoundJoin)
    painter.setPen(pen)
    painter.setBrush(QColor(color))
    s = size / 18.0
    # speaker body
    poly = QPolygonF([
        QPointF(2 * s, 6.5 * s), QPointF(5 * s, 6.5 * s),
        QPointF(8.5 * s, 3.5 * s), QPointF(8.5 * s, 14.5 * s),
        QPointF(5 * s, 11.5 * s), QPointF(2 * s, 11.5 * s),
    ])
    painter.drawPolygon(poly)
    # sound waves
    painter.setBrush(Qt.NoBrush)
    painter.drawArc(QRectF(7.5 * s, 4.5 * s, 7 * s, 9 * s), -50 * 16, 100 * 16)
    painter.drawArc(QRectF(7.5 * s, 2.0 * s, 11 * s, 14 * s), -50 * 16, 100 * 16)
    painter.end()
    return QIcon(pixmap)


def make_pin_icon(color="#6B5848", size=20):
    """Draw a simple pushpin icon used by the popup's pin button."""
    pixmap = QPixmap(size, size)
    pixmap.fill(Qt.transparent)
    painter = QPainter(pixmap)
    painter.setRenderHint(QPainter.Antialiasing, True)
    col = QColor(color)
    s = size / 18.0
    # Thumbtack head
    painter.setPen(Qt.NoPen)
    painter.setBrush(col)
    painter.drawRoundedRect(QRectF(4.5 * s, 1.8 * s, 9.0 * s, 5.2 * s), 2.4 * s, 2.4 * s)
    # Thumbtack neck
    painter.drawPolygon(QPolygonF([
        QPointF(6.8 * s, 7.0 * s), QPointF(11.2 * s, 7.0 * s),
        QPointF(10.2 * s, 11.2 * s), QPointF(7.8 * s, 11.2 * s),
    ]))
    # Needle
    pen = QPen(col)
    pen.setWidthF(1.7 * s)
    pen.setCapStyle(Qt.RoundCap)
    painter.setPen(pen)
    painter.drawLine(QPointF(9.0 * s, 11.0 * s), QPointF(9.0 * s, 17.0 * s))
    painter.end()
    return QIcon(pixmap)


class ClickableLabel(QLabel):
    """Text label that acts like a link when clicked (used for dictionary words)."""

    clicked = pyqtSignal(str)

    def __init__(self, text="", word="", parent=None):
        super().__init__(text, parent)
        self._word = word
        self.setCursor(Qt.PointingHandCursor)
        self.setToolTip(f"查看 {word} 的释义" if word else "")
        self.setTextInteractionFlags(Qt.NoTextInteraction)

    def mouseReleaseEvent(self, event):
        if event.button() == Qt.LeftButton and self.rect().contains(event.pos()):
            if self._word:
                self.clicked.emit(self._word)
                event.accept()
                return
        super().mouseReleaseEvent(event)


# ---------------------------------------------------------------------------
# Threads
# ---------------------------------------------------------------------------
class WorkerThread(QThread):
    """Runs a bound function on a thread"""

    def __init__(self, bound_worker_function):
        super().__init__()
        self.bound_worker_function = bound_worker_function
        self.finished.connect(self.deleteLater)

    def run(self):
        self.bound_worker_function()


class TranslationThread(QThread):
    send_text_update = pyqtSignal(str)
    send_result = pyqtSignal(str, str, str, str)

    def __init__(
        self,
        translation_function,
        show_loading_message,
        input_text="",
        from_name="",
        to_name="",
    ):
        super().__init__()
        self.translation_function = translation_function
        self.show_loading_message = show_loading_message
        self.input_text = input_text
        self.from_name = from_name
        self.to_name = to_name

    def run(self):
        if self.show_loading_message:
            self.send_text_update.emit("翻译中…")
        try:
            translated_text = self.translation_function()
        except Exception as e:  # pragma: no cover - defensive
            error(e)
            translated_text = ""
        self.send_result.emit(
            translated_text, self.input_text, self.from_name, self.to_name
        )


class FunctionThread(QThread):
    """Run an arbitrary callable in a thread and emit its result."""

    result = pyqtSignal(object)

    def __init__(self, fn, parent=None):
        super().__init__(parent)
        self.fn = fn
        self.finished.connect(self.deleteLater)

    def run(self):
        try:
            res = self.fn()
        except Exception as e:  # pragma: no cover - defensive
            res = {"error": True, "exception": str(e)}
        self.result.emit(res)


# ---------------------------------------------------------------------------
# Flow layout for history chips
# ---------------------------------------------------------------------------
class FlowLayout(QLayout):
    def __init__(self, parent=None, margin=0, hspacing=8, vspacing=8):
        super().__init__(parent)
        self._items = []
        self._hspacing = hspacing
        self._vspacing = vspacing
        self.setContentsMargins(margin, margin, margin, margin)

    def addItem(self, item):
        self._items.append(item)

    def count(self):
        return len(self._items)

    def itemAt(self, index):
        if 0 <= index < len(self._items):
            return self._items[index]
        return None

    def takeAt(self, index):
        if 0 <= index < len(self._items):
            return self._items.pop(index)
        return None

    def expandingDirections(self):
        return Qt.Orientations(Qt.Orientation(0))

    def hasHeightForWidth(self):
        return True

    def heightForWidth(self, width):
        return self._do_layout(QRect(0, 0, width, 0), True)

    def setGeometry(self, rect):
        super().setGeometry(rect)
        self._do_layout(rect, False)

    def sizeHint(self):
        return self.minimumSize()

    def minimumSize(self):
        size = QSize()
        for item in self._items:
            size = size.expandedTo(item.minimumSize())
        margins = self.contentsMargins()
        size += QSize(margins.left() + margins.right(), margins.top() + margins.bottom())
        return size

    def _do_layout(self, rect, test_only):
        margins = self.contentsMargins()
        effective = rect.adjusted(margins.left(), margins.top(), -margins.right(), -margins.bottom())
        x = effective.x()
        y = effective.y()
        line_height = 0
        for item in self._items:
            widget = item.widget()
            if widget is not None and widget.isHidden():
                continue
            next_x = x + item.sizeHint().width() + self._hspacing
            if next_x - self._hspacing > effective.right() and line_height > 0:
                x = effective.x()
                y = y + line_height + self._vspacing
                next_x = x + item.sizeHint().width() + self._hspacing
                line_height = 0
            if not test_only:
                item.setGeometry(QRect(QPoint(x, y), item.sizeHint()))
            x = next_x
            line_height = max(line_height, item.sizeHint().height())
        return y + line_height - rect.y() + margins.bottom()


# ---------------------------------------------------------------------------
# Package management windows (kept as before)
# ---------------------------------------------------------------------------
class WorkerStatusButton(QPushButton):
    class Status(Enum):
        NOT_STARTED = 0
        RUNNING = 1
        DONE = 2

    def __init__(self, text, bound_worker_function):
        super().__init__(text)
        self.text = text
        self.bound_worker_function = bound_worker_function
        self.clicked.connect(self.clicked_handler)
        self.set_status(self.Status.NOT_STARTED)

    def clicked_handler(self):
        info("WorkerStatusButton clicked_handler")
        if self.status == self.Status.NOT_STARTED:
            self.worker_thread = WorkerThread(self.bound_worker_function)
            self.worker_thread.finished.connect(self.finished_handler)
            self.set_status(self.Status.RUNNING)
            self.worker_thread.start()

    def finished_handler(self):
        info("WorkerStatusButton finished_handler")
        self.set_status(self.Status.DONE)

    def set_status(self, status):
        self.status = status
        if self.status == self.Status.NOT_STARTED:
            self.setText(self.text)
        elif self.status == self.Status.RUNNING:
            self.setText("⌛")
        elif self.status == self.Status.DONE:
            self.setText("✓")


class PackagesTable(QTableWidget):
    packages_changed = pyqtSignal()

    class TableContent(Enum):
        INSTALLED = 0
        AVAILABLE = 1

    class AvailableActions(Enum):
        UNINSTALL = 0
        INSTALL = 1

    def __init__(self, table_content, available_actions):
        super().__init__()
        self.table_content = table_content
        self.available_actions = available_actions

        self.setSizeAdjustPolicy(QAbstractScrollArea.AdjustToContents)
        self.setSizePolicy(QSizePolicy.Expanding, QSizePolicy.Expanding)
        headers = ["Readme", "Name", "Package name", "From code", "To code", "Version"]
        if self.AvailableActions.UNINSTALL in self.available_actions:
            headers.append("Uninstall")
        if self.AvailableActions.INSTALL in self.available_actions:
            headers.append("Install")
        self.setColumnCount(len(headers))
        self.setHorizontalHeaderLabels(headers)
        self.verticalHeader().setVisible(False)
        self.horizontalHeader().setSectionResizeMode(QHeaderView.ResizeToContents)
        self.horizontalHeader().setSectionResizeMode(1, QHeaderView.Stretch)
        self.horizontalHeader().setSectionResizeMode(2, QHeaderView.Stretch)
        self.STRETCH_COLUMN_MIN_PADDING = 50
        self.horizontalHeader().setDefaultAlignment(Qt.AlignLeft)

        self.installed_packages = package.get_installed_packages()

    def get_packages(self):
        if self.table_content == self.TableContent.AVAILABLE:
            package.update_package_index()
            packages = package.get_available_packages()
        elif self.table_content == self.TableContent.INSTALLED:
            packages = package.get_installed_packages()
        else:
            raise Exception("Invalid table content")
        return list(filter(lambda x: x.type != "sbd", packages))

    def populate(self):
        packages = self.get_packages()

        self.setRowCount(len(packages))
        for i, pkg in enumerate(packages):
            name = str(pkg)
            package_name = package.argospm_package_name(pkg)
            package_version = pkg.package_version
            from_code = pkg.from_code
            to_code = pkg.to_code
            pkg = packages[i]
            readme_button = QPushButton("view")
            bound_view_package_readme_function = partial(self.view_package_readme, pkg)
            readme_button.clicked.connect(bound_view_package_readme_function)
            row_index = 0
            self.setCellWidget(i, row_index, readme_button)
            row_index += 1
            self.setItem(i, row_index, QTableWidgetItem(name))
            row_index += 1
            self.setItem(i, row_index, QTableWidgetItem(package_name))
            row_index += 1
            self.setItem(i, row_index, QTableWidgetItem(from_code))
            row_index += 1
            self.setItem(i, row_index, QTableWidgetItem(to_code))
            row_index += 1
            self.setItem(i, row_index, QTableWidgetItem(package_version))
            row_index += 1
            if self.AvailableActions.UNINSTALL in self.available_actions:
                uninstall_button = QPushButton("🗑")
                bound_uninstall_function = partial(
                    PackagesTable.uninstall_package, self, pkg
                )
                uninstall_button.clicked.connect(bound_uninstall_function)
                self.setCellWidget(i, row_index, uninstall_button)
                row_index += 1
            if self.AvailableActions.INSTALL in self.available_actions:
                if pkg not in self.installed_packages:
                    bound_install_function = partial(
                        PackagesTable.install_package, self, pkg
                    )
                    install_button = WorkerStatusButton("⬇", bound_install_function)
                    self.setCellWidget(i, row_index, install_button)
                else:
                    self.setItem(i, row_index, QTableWidgetItem("Installed"))
                row_index += 1
        self.setMinimumSize(QSize(0, 0))
        self.resizeColumnsToContents()
        self.adjustSize()
        header_width = self.horizontalHeader().length()
        self.setMinimumSize(
            QSize(header_width + self.STRETCH_COLUMN_MIN_PADDING * 2, 0)
        )

    def uninstall_package(self, pkg):
        try:
            package.uninstall(pkg)
        except OSError as e:
            if "SNAP" in os.environ:
                error_message_box = QMessageBox()
                error_message_box.setWindowTitle("Error")
                error_message_box.setText(
                    "Error deleting package: \n"
                    + "Packages pre-installed in a snap archive can't be deleted"
                )
                error_message_box.setIcon(QMessageBox.Warning)
                error_message_box.exec_()
            else:
                raise e
        self.packages_changed.emit()
        self.populate()
        self.packages_changed.emit()

    def install_package(self, pkg):
        download_path = pkg.download()
        package.install_from_path(download_path)
        os.remove(download_path)
        self.packages_changed.emit()

    def view_package_readme(self, pkg):
        about_message_box = QMessageBox()
        about_message_box.setWindowTitle(str(pkg))
        about_message_box.setText(pkg.get_description())
        about_message_box.setIcon(QMessageBox.Information)
        about_message_box.exec_()


class ManagePackagesWindow(QWidget):
    packages_changed = pyqtSignal()

    def __init__(self):
        super().__init__()
        self.setWindowTitle("语言包管理")
        self.resize(1080, 560)

        self.packages_table = PackagesTable(
            PackagesTable.TableContent.INSTALLED,
            [PackagesTable.AvailableActions.UNINSTALL],
        )

        def open_download_packages_view(self):
            self.download_packages_window = DownloadPackagesWindow()
            self.download_packages_window.packages_changed.connect(
                partial(PackagesTable.populate, self.packages_table)
            )
            self.download_packages_window.show()
            self.download_packages_window.packages_changed.connect(
                self.packages_changed.emit
            )

        self.download_packages_button = QPushButton("Download packages")
        self.download_packages_button.clicked.connect(
            partial(open_download_packages_view, self)
        )
        self.install_package_file_button = QPushButton("Install package file")
        self.install_package_file_button.clicked.connect(self.add_packages)

        self.add_packages_row_layout = QHBoxLayout()
        self.add_packages_row_layout.addWidget(self.download_packages_button)
        self.add_packages_row_layout.addWidget(self.install_package_file_button)
        self.add_packages_row_layout.addStretch()

        self.packages_table.packages_changed.connect(self.packages_changed.emit)
        self.packages_table.populate()
        self.packages_layout = QVBoxLayout()
        self.packages_layout.addWidget(self.packages_table)

        self.layout = QVBoxLayout()
        self.layout.setContentsMargins(18, 18, 18, 18)
        self.layout.setSpacing(12)
        self.layout.addLayout(self.add_packages_row_layout)
        self.layout.addLayout(self.packages_layout)
        self.layout.addStretch()
        self.setLayout(self.layout)

    def add_packages(self):
        file_dialog = QFileDialog()
        filepaths = file_dialog.getOpenFileNames(
            self,
            "Select .argosmodel package files",
            str(Path.home()),
            "Argos Models (*.argosmodel)",
        )[0]
        if len(filepaths) > 0:
            for file_path in filepaths:
                package.install_from_path(file_path)
            self.packages_changed.emit()
            self.packages_table.populate()


class DownloadPackagesWindow(QWidget):
    packages_changed = pyqtSignal()

    def __init__(self):
        super().__init__()
        self.setWindowTitle("下载语言包")
        self.resize(1080, 600)
        package.update_package_index()
        available_packages = package.get_available_packages()
        self.packages_table = PackagesTable(
            PackagesTable.TableContent.AVAILABLE,
            [PackagesTable.AvailableActions.INSTALL],
        )
        self.packages_table.packages_changed.connect(self.packages_changed.emit)
        self.packages_table.populate()
        self.packages_layout = QVBoxLayout()
        self.packages_layout.addWidget(self.packages_table)

        self.layout = QVBoxLayout()
        self.layout.setContentsMargins(18, 18, 18, 18)
        self.layout.addLayout(self.packages_layout)
        self.layout.addStretch()
        self.setLayout(self.layout)


# ---------------------------------------------------------------------------
# Chinese, redesigned package management windows
# ---------------------------------------------------------------------------
def _show_chinese_box(parent, title, text, icon=QMessageBox.Information):
    box = QMessageBox(parent)
    box.setWindowTitle(title)
    box.setText(text)
    box.setIcon(icon)
    ok_btn = box.addButton("确定", QMessageBox.AcceptRole)
    box.exec_()
    return ok_btn


def _wrap_cell(widget, align=Qt.AlignLeft | Qt.AlignVCenter):
    holder = QWidget()
    layout = QHBoxLayout(holder)
    layout.setContentsMargins(8, 4, 8, 4)
    layout.setSpacing(0)
    layout.addWidget(widget, 0, align)
    layout.addStretch()
    return holder


class WorkerStatusButton(QPushButton):
    class Status(Enum):
        NOT_STARTED = 0
        RUNNING = 1
        DONE = 2

    def __init__(self, text, bound_worker_function, on_done=None):
        super().__init__(text)
        self.base_text = text
        self.bound_worker_function = bound_worker_function
        self.on_done = on_done
        self._worker_error = None
        self.setObjectName("installButton")
        self.setCursor(Qt.PointingHandCursor)
        self.setMinimumWidth(96)
        self.clicked.connect(self.clicked_handler)
        self.set_status(self.Status.NOT_STARTED)

    def clicked_handler(self):
        if self.status != self.Status.NOT_STARTED:
            return
        self._worker_error = None
        self.worker_thread = WorkerThread(self._run_worker)
        self.worker_thread.finished.connect(self.finished_handler)
        self.set_status(self.Status.RUNNING)
        self.worker_thread.start()

    def _run_worker(self):
        try:
            self.bound_worker_function()
        except Exception as exc:  # pragma: no cover - defensive
            self._worker_error = exc

    def finished_handler(self):
        if self._worker_error is not None:
            self.set_status(self.Status.NOT_STARTED)
            _show_chinese_box(
                self.window(),
                "安装失败",
                f"安装语言包时出错：{self._worker_error}",
                QMessageBox.Warning,
            )
            return
        self.set_status(self.Status.DONE)
        if self.on_done is not None:
            QTimer.singleShot(0, self.on_done)

    def set_status(self, status):
        self.status = status
        if status == self.Status.NOT_STARTED:
            self.setText(self.base_text)
            self.setEnabled(True)
        elif status == self.Status.RUNNING:
            self.setText("安装中…")
            self.setEnabled(False)
        elif status == self.Status.DONE:
            self.setText("已安装 ✓")
            self.setEnabled(False)


class PackagesTable(QTableWidget):
    packages_changed = pyqtSignal()

    class TableContent(Enum):
        INSTALLED = 0
        AVAILABLE = 1

    class AvailableActions(Enum):
        UNINSTALL = 0
        INSTALL = 1

    HEADERS = ["语言包", "源语言", "目标语言", "版本", "说明", "操作"]

    def __init__(self, table_content, available_actions):
        super().__init__()
        self.table_content = table_content
        self.available_actions = available_actions
        self.packages = []

        self.setColumnCount(len(self.HEADERS))
        self.setHorizontalHeaderLabels(self.HEADERS)
        self.verticalHeader().setVisible(False)
        self.verticalHeader().setDefaultSectionSize(56)
        self.setSelectionMode(QAbstractItemView.NoSelection)
        self.setEditTriggers(QAbstractItemView.NoEditTriggers)
        self.setShowGrid(False)
        self.setFocusPolicy(Qt.NoFocus)
        self.setAlternatingRowColors(False)
        self.setSizePolicy(QSizePolicy.Expanding, QSizePolicy.Expanding)

        header = self.horizontalHeader()
        header.setFixedHeight(46)
        header.setDefaultAlignment(Qt.AlignLeft | Qt.AlignVCenter)
        header.setSectionResizeMode(0, QHeaderView.Stretch)
        for col in range(1, len(self.HEADERS)):
            header.setSectionResizeMode(col, QHeaderView.ResizeToContents)
        header.setSectionResizeMode(4, QHeaderView.Fixed)
        self.setColumnWidth(4, 122)
        header.setSectionResizeMode(5, QHeaderView.Fixed)
        self.setColumnWidth(5, 122)

        self.installed_packages = []

    def _installed_names(self):
        try:
            return {package.argospm_package_name(p) for p in package.get_installed_packages()}
        except Exception:
            return set()

    def get_packages(self):
        if self.table_content == self.TableContent.AVAILABLE:
            packages = read_local_available_packages(force_refresh=False)
        elif self.table_content == self.TableContent.INSTALLED:
            packages = package.get_installed_packages()
        else:
            raise Exception("Invalid table content")
        result = [p for p in packages if getattr(p, "type", None) != "sbd"]
        if self.table_content == self.TableContent.AVAILABLE:
            result.sort(key=lambda p: (p.from_code, p.to_code, str(p)))
        return result

    def populate(self, packages=None):
        if packages is None:
            packages = self.get_packages()
        self.packages = list(packages)
        installed_names = self._installed_names()

        self.setRowCount(len(self.packages))
        for i, pkg in enumerate(self.packages):
            package_name = package.argospm_package_name(pkg)
            from_code = getattr(pkg, "from_code", "")
            to_code = getattr(pkg, "to_code", "")
            from_name = lang_display_code(
                from_code, getattr(pkg, "from_name", "") or ""
            )
            to_name = lang_display_code(
                to_code, getattr(pkg, "to_name", "") or ""
            )
            title = f"{from_name} → {to_name}"

            name_item = QTableWidgetItem(title)
            name_item.setToolTip(f"包名：{package_name}\n{str(pkg)}")
            self.setItem(i, 0, name_item)
            self.setItem(i, 1, QTableWidgetItem(from_name))
            self.setItem(i, 2, QTableWidgetItem(to_name))
            self.setItem(i, 3, QTableWidgetItem(str(getattr(pkg, "package_version", ""))))

            readme_button = QPushButton("查看说明")
            readme_button.setObjectName("tableActionButton")
            readme_button.setCursor(Qt.PointingHandCursor)
            readme_button.clicked.connect(partial(self.view_package_readme, pkg))
            self.setCellWidget(i, 4, _wrap_cell(readme_button))

            action_widget = None
            if self.AvailableActions.UNINSTALL in self.available_actions:
                action_widget = QPushButton("卸载")
                action_widget.setObjectName("dangerButton")
                action_widget.setCursor(Qt.PointingHandCursor)
                action_widget.clicked.connect(partial(self.uninstall_package, pkg))
            elif self.AvailableActions.INSTALL in self.available_actions:
                if package_name in installed_names:
                    label = QLabel("已安装")
                    label.setObjectName("installedBadge")
                    action_widget = label
                else:
                    action_widget = WorkerStatusButton(
                        "安装",
                        partial(self.install_package, pkg),
                        on_done=self._refresh_after_install,
                    )
            if action_widget is not None:
                self.setCellWidget(i, 5, _wrap_cell(action_widget))
            self.setRowHeight(i, 56)

    def _refresh_after_install(self):
        current = list(self.packages)
        self.populate(current)
        self.packages_changed.emit()

    def uninstall_package(self, pkg):
        try:
            package.uninstall(pkg)
        except Exception as exc:
            _show_chinese_box(
                self.window(),
                "卸载失败",
                f"删除语言包时出错：{exc}",
                QMessageBox.Warning,
            )
            return
        current = [p for p in self.packages if package.argospm_package_name(p) != package.argospm_package_name(pkg)]
        self.populate(current)
        self.packages_changed.emit()

    def install_package(self, pkg):
        download_path = pkg.download()
        try:
            package.install_from_path(download_path)
        finally:
            try:
                os.remove(download_path)
            except OSError:
                pass

    def view_package_readme(self, pkg):
        description = ""
        try:
            description = pkg.get_description() or ""
        except Exception:
            description = ""
        if not description.strip():
            description = "该语言包没有提供详细说明。"
        from_name = lang_display_code(getattr(pkg, "from_code", ""))
        to_name = lang_display_code(getattr(pkg, "to_code", ""))
        _show_chinese_box(
            self.window(),
            f"语言包说明 - {from_name} → {to_name}",
            description,
            QMessageBox.Information,
        )


class ManagePackagesWindow(QWidget):
    packages_changed = pyqtSignal()

    def __init__(self):
        super().__init__()
        self.setObjectName("dialogRoot")
        self.setWindowTitle("语言包管理")
        self.resize(1120, 640)
        self.setMinimumSize(920, 520)
        icon_path = Path(os.path.dirname(__file__)) / "img" / "icon.png"
        if icon_path.exists():
            self.setWindowIcon(QIcon(str(icon_path)))

        root_layout = QVBoxLayout(self)
        root_layout.setContentsMargins(28, 24, 28, 24)
        root_layout.setSpacing(16)

        header = QHBoxLayout()
        header.setSpacing(12)
        title_col = QVBoxLayout()
        title_col.setSpacing(4)
        title = QLabel("语言包管理")
        title.setObjectName("pageTitle")
        subtitle = QLabel("查看或卸载已安装的离线翻译语言包，也可以安装新的语言包。")
        subtitle.setObjectName("pageSubtitle")
        title_col.addWidget(title)
        title_col.addWidget(subtitle)
        header.addLayout(title_col, 1)

        self.download_packages_button = QPushButton("下载语言包")
        self.download_packages_button.setObjectName("primaryButton")
        self.download_packages_button.setCursor(Qt.PointingHandCursor)
        self.download_packages_button.clicked.connect(self.open_download_packages_view)
        self.install_package_file_button = QPushButton("安装本地语言包")
        self.install_package_file_button.setObjectName("ghostButton")
        self.install_package_file_button.setCursor(Qt.PointingHandCursor)
        self.install_package_file_button.clicked.connect(self.add_packages)
        header.addWidget(self.download_packages_button, 0, Qt.AlignBottom)
        header.addWidget(self.install_package_file_button, 0, Qt.AlignBottom)
        root_layout.addLayout(header)

        table_card = QFrame()
        table_card.setObjectName("tableCard")
        card_layout = QVBoxLayout(table_card)
        card_layout.setContentsMargins(14, 12, 14, 12)
        card_layout.setSpacing(10)

        card_header = QHBoxLayout()
        section_title = QLabel("已安装的语言包")
        section_title.setObjectName("sectionTitle")
        self.count_label = QLabel("")
        self.count_label.setObjectName("pageSubtitle")
        card_header.addWidget(section_title)
        card_header.addWidget(self.count_label)
        card_header.addStretch()
        card_layout.addLayout(card_header)

        self.packages_table = PackagesTable(
            PackagesTable.TableContent.INSTALLED,
            [PackagesTable.AvailableActions.UNINSTALL],
        )
        self.packages_table.packages_changed.connect(self._on_table_changed)
        card_layout.addWidget(self.packages_table, 1)
        root_layout.addWidget(table_card, 1)

        hint = QLabel("提示：语言包安装后即可离线翻译；卸载语言包不会影响你的翻译历史。")
        hint.setObjectName("tipText")
        root_layout.addWidget(hint)

        self.reload_installed()

    def _on_table_changed(self):
        self._update_count()
        self.packages_changed.emit()

    def _update_count(self):
        count = self.packages_table.rowCount()
        self.count_label.setText(f"共 {count} 个")

    def reload_installed(self):
        try:
            packages = self.packages_table.get_packages()
            self.packages_table.populate(packages)
        except Exception as exc:
            _show_chinese_box(self, "读取失败", f"读取已安装语言包失败：{exc}", QMessageBox.Warning)
        self._update_count()

    def open_download_packages_view(self):
        win = getattr(self, "download_packages_window", None)
        if win is None:
            win = DownloadPackagesWindow()
            win.packages_changed.connect(self._on_download_changed)
            self.download_packages_window = win
        win.show()
        win.raise_()
        win.activateWindow()

    def _on_download_changed(self):
        self.reload_installed()
        self.packages_changed.emit()

    def add_packages(self):
        filepaths, _ = QFileDialog.getOpenFileNames(
            self,
            "选择语言包文件",
            str(Path.home()),
            "Argos 语言包 (*.argosmodel)",
        )
        if not filepaths:
            return
        installed = 0
        failed = []
        for file_path in filepaths:
            try:
                package.install_from_path(file_path)
                installed += 1
            except Exception as exc:
                failed.append(f"{Path(file_path).name}: {exc}")
        self.reload_installed()
        if installed:
            self.packages_changed.emit()
            _show_chinese_box(self, "安装完成", f"已成功安装 {installed} 个语言包。")
        if failed:
            _show_chinese_box(self, "部分语言包安装失败", "\n".join(failed), QMessageBox.Warning)


class DownloadPackagesWindow(QWidget):
    packages_changed = pyqtSignal()

    def __init__(self):
        super().__init__()
        self.setObjectName("dialogRoot")
        self.setWindowTitle("下载语言包")
        self.resize(1160, 700)
        self.setMinimumSize(980, 580)
        icon_path = Path(os.path.dirname(__file__)) / "img" / "icon.png"
        if icon_path.exists():
            self.setWindowIcon(QIcon(str(icon_path)))
        self.all_packages = []
        self._load_thread = None
        self._loading = False
        self._filter_timer = QTimer(self)
        self._filter_timer.setSingleShot(True)
        self._filter_timer.setInterval(180)
        self._filter_timer.timeout.connect(self.apply_filter)

        root_layout = QVBoxLayout(self)
        root_layout.setContentsMargins(28, 24, 28, 24)
        root_layout.setSpacing(16)

        header = QHBoxLayout()
        header.setSpacing(12)
        title_col = QVBoxLayout()
        title_col.setSpacing(4)
        title = QLabel("下载语言包")
        title.setObjectName("pageTitle")
        subtitle = QLabel("从 Argos 官方语言包仓库获取更多语言，安装后即可离线使用（需要联网）。")
        subtitle.setObjectName("pageSubtitle")
        title_col.addWidget(title)
        title_col.addWidget(subtitle)
        header.addLayout(title_col, 1)
        self.refresh_button = QPushButton("刷新列表")
        self.refresh_button.setObjectName("ghostButton")
        self.refresh_button.setCursor(Qt.PointingHandCursor)
        self.refresh_button.clicked.connect(lambda: self.load_packages(force_refresh=True))
        header.addWidget(self.refresh_button, 0, Qt.AlignBottom)
        root_layout.addLayout(header)

        search_row = QHBoxLayout()
        search_row.setSpacing(12)
        self.search_edit = QLineEdit()
        self.search_edit.setObjectName("searchEdit")
        self.search_edit.setPlaceholderText("搜索语言包，例如：日语、法语、英语…")
        self.search_edit.setClearButtonEnabled(True)
        self.search_edit.textChanged.connect(lambda _: self._filter_timer.start())
        self.count_label = QLabel("")
        self.count_label.setObjectName("pageSubtitle")
        search_row.addWidget(self.search_edit, 1)
        search_row.addWidget(self.count_label)
        root_layout.addLayout(search_row)

        table_card = QFrame()
        table_card.setObjectName("tableCard")
        card_layout = QVBoxLayout(table_card)
        card_layout.setContentsMargins(14, 12, 14, 12)
        card_layout.setSpacing(0)

        self.content_stack = QStackedWidget()

        # Loading page
        self.loading_page = QWidget()
        loading_layout = QVBoxLayout(self.loading_page)
        loading_layout.addStretch()
        loading_label = QLabel("正在获取语言包列表，请稍候…")
        loading_label.setObjectName("loadingLabel")
        loading_label.setAlignment(Qt.AlignCenter)
        loading_layout.addWidget(loading_label)
        loading_layout.addStretch()
        self.content_stack.addWidget(self.loading_page)

        # Error page
        self.error_page = QWidget()
        error_layout = QVBoxLayout(self.error_page)
        error_layout.addStretch()
        self.error_label = QLabel("")
        self.error_label.setObjectName("errorText")
        self.error_label.setAlignment(Qt.AlignCenter)
        self.error_label.setWordWrap(True)
        retry_button = QPushButton("重新加载")
        retry_button.setObjectName("primaryButton")
        retry_button.setCursor(Qt.PointingHandCursor)
        retry_button.clicked.connect(lambda: self.load_packages(force_refresh=True))
        error_layout.addWidget(self.error_label)
        error_layout.addWidget(retry_button, 0, Qt.AlignHCenter)
        error_layout.addStretch()
        self.content_stack.addWidget(self.error_page)

        # Table page
        self.table_page = QWidget()
        table_layout = QVBoxLayout(self.table_page)
        table_layout.setContentsMargins(0, 0, 0, 0)
        self.packages_table = PackagesTable(
            PackagesTable.TableContent.AVAILABLE,
            [PackagesTable.AvailableActions.INSTALL],
        )
        self.packages_table.packages_changed.connect(self._on_table_changed)
        table_layout.addWidget(self.packages_table)
        self.content_stack.addWidget(self.table_page)

        card_layout.addWidget(self.content_stack)
        root_layout.addWidget(table_card, 1)

        hint = QLabel("提示：列表优先读取本地缓存；需要获取最新语言包时点击右上角“刷新列表”。")
        hint.setObjectName("tipText")
        root_layout.addWidget(hint)

        self.search_edit.setEnabled(False)
        self.load_packages()

    def _on_table_changed(self):
        self.packages_changed.emit()

    def _fetch_packages(self, force_refresh=False):
        return read_local_available_packages(force_refresh=force_refresh)

    def load_packages(self, force_refresh=False):
        if self._loading:
            return
        # Instant path: reuse the locally cached index (no network request).
        if not force_refresh and _AVAILABLE_PACKAGES_CACHE is not None:
            self._apply_packages(list(_AVAILABLE_PACKAGES_CACHE))
            return
        self._loading = True
        self.content_stack.setCurrentWidget(self.loading_page)
        self.refresh_button.setEnabled(False)
        self.search_edit.setEnabled(False)
        self.count_label.setText("正在加载…")
        thread = FunctionThread(
            partial(self._fetch_packages, force_refresh=force_refresh), self
        )
        self._load_thread = thread
        thread.result.connect(self._on_packages_loaded)
        thread.start()

    def _apply_packages(self, packages):
        self.refresh_button.setEnabled(True)
        self.search_edit.setEnabled(True)
        self.all_packages = list(packages or [])
        self.apply_filter()
        self.content_stack.setCurrentWidget(self.table_page)

    def _on_packages_loaded(self, result):
        self._loading = False
        if isinstance(result, dict) and result.get("error"):
            self.refresh_button.setEnabled(True)
            self.error_label.setText(
                "获取语言包列表失败，请检查网络连接后重试。\n" + str(result.get("exception", ""))
            )
            self.count_label.setText("加载失败")
            self.content_stack.setCurrentWidget(self.error_page)
            return
        self._apply_packages(result if isinstance(result, list) else [])

    def apply_filter(self):
        query = self.search_edit.text().strip().lower()
        if query:
            filtered = []
            for pkg in self.all_packages:
                from_name = lang_display_code(
                    getattr(pkg, "from_code", ""), getattr(pkg, "from_name", "") or ""
                )
                to_name = lang_display_code(
                    getattr(pkg, "to_code", ""), getattr(pkg, "to_name", "") or ""
                )
                haystack = " ".join([
                    str(pkg), from_name, to_name,
                    getattr(pkg, "from_code", ""), getattr(pkg, "to_code", ""),
                    package.argospm_package_name(pkg),
                ]).lower()
                if query in haystack:
                    filtered.append(pkg)
        else:
            filtered = list(self.all_packages)
        self.packages_table.populate(filtered)
        total = len(self.all_packages)
        shown = len(filtered)
        if query:
            self.count_label.setText(f"共 {total} 个，筛选出 {shown} 个")
        else:
            self.count_label.setText(f"共 {total} 个可用语言包")


# ---------------------------------------------------------------------------
# Language selector popup (quick row + search + two-column grouped list)
# ---------------------------------------------------------------------------
class LanguagePopup(QFrame):
    language_selected = pyqtSignal(str)

    def __init__(self, languages, current_code, parent=None):
        # Deliberately NOT Qt.Popup: a system-popup grab can leave the whole
        # desktop unclickable if focus handling goes wrong on Windows.
        super().__init__(
            parent,
            Qt.Tool
            | Qt.FramelessWindowHint
            | Qt.WindowStaysOnTopHint
            | Qt.NoDropShadowWindowHint,
        )
        self.setAttribute(Qt.WA_TranslucentBackground, False)
        self.setObjectName("langPopupWindow")
        self.languages = list(languages)  # [(code, display_name), ...]
        self.current_code = current_code
        self._search_text = ""
        self._left_was_down = False
        self._outside_timer = QTimer(self)
        self._outside_timer.setInterval(70)
        self._outside_timer.timeout.connect(self._check_outside_click)

        outer = QVBoxLayout(self)
        outer.setContentsMargins(0, 0, 0, 0)
        card = QFrame()
        card.setObjectName("langPopupCard")
        outer.addWidget(card)

        layout = QVBoxLayout(card)
        layout.setContentsMargins(18, 16, 18, 16)
        layout.setSpacing(12)

        # Quick language row (includes auto-detect when offered for source)
        quick_row = QHBoxLayout()
        quick_row.setSpacing(6)
        available_codes = [c for c, _ in self.languages]
        quick_codes = []
        if "__auto__" in available_codes:
            quick_codes.append("__auto__")
        for c in LANG_QUICK_ORDER:
            if c in available_codes and c not in quick_codes:
                quick_codes.append(c)
        if not quick_codes:
            quick_codes = available_codes[:6]
        quick_codes = quick_codes[:6]
        self._quick_buttons = {}
        display_by_code = dict(self.languages)
        for code in quick_codes:
            btn = QPushButton(display_by_code[code])
            btn.setObjectName("quickLangActive" if code == current_code else "quickLang")
            btn.setCursor(Qt.PointingHandCursor)
            btn.setFlat(True)
            btn.clicked.connect(partial(self._choose, code))
            quick_row.addWidget(btn)
            self._quick_buttons[code] = btn
        quick_row.addStretch()
        layout.addLayout(quick_row)

        # Search box
        self.search_edit = QLineEdit()
        self.search_edit.setObjectName("langSearch")
        self.search_edit.setPlaceholderText("搜索语言")
        self.search_edit.setClearButtonEnabled(True)
        self.search_edit.textChanged.connect(self._on_search_changed)
        layout.addWidget(self.search_edit)

        divider = QFrame()
        divider.setObjectName("hDivider")
        layout.addWidget(divider)

        # Two-column grouped list
        self.list_scroll = QScrollArea()
        self.list_scroll.setWidgetResizable(True)
        self.list_scroll.setFrameShape(QFrame.NoFrame)
        self.list_scroll.setHorizontalScrollBarPolicy(Qt.ScrollBarAlwaysOff)
        self.list_scroll.setMinimumHeight(220)
        self.list_scroll.setMaximumHeight(320)
        self.list_container = QWidget()
        self.list_layout = QHBoxLayout(self.list_container)
        self.list_layout.setContentsMargins(0, 0, 0, 0)
        self.list_layout.setSpacing(28)
        self.list_scroll.setWidget(self.list_container)
        layout.addWidget(self.list_scroll)

        self._rebuild_list()

    def _on_search_changed(self, text):
        self._search_text = text.strip().lower()
        self._rebuild_list()

    def _clear_list_layout(self):
        while self.list_layout.count():
            item = self.list_layout.takeAt(0)
            widget = item.widget()
            if widget is not None:
                widget.deleteLater()
            else:
                child_layout = item.layout()
                if child_layout is not None:
                    while child_layout.count():
                        sub = child_layout.takeAt(0)
                        sub_widget = sub.widget()
                        if sub_widget is not None:
                            sub_widget.deleteLater()

    def _rebuild_list(self):
        self._clear_list_layout()
        query = getattr(self, "_search_text", "")
        items = [
            (code, disp)
            for code, disp in self.languages
            if code != "__auto__"
            and (not query or query in disp.lower() or query in code.lower())
        ]

        if not items:
            empty = QLabel("未找到匹配的语言")
            empty.setObjectName("dictStatus")
            self.list_layout.addWidget(empty)
            self.list_layout.addStretch()
            return

        groups = {}
        for code, disp in items:
            letter = LANG_INITIAL.get(disp, disp[0].upper() if disp else "#")
            groups.setdefault(letter, []).append((code, disp))
        sorted_letters = sorted(groups.keys())
        mid = (len(sorted_letters) + 1) // 2
        columns = [sorted_letters[:mid], sorted_letters[mid:]]

        for letters in columns:
            col_layout = QVBoxLayout()
            col_layout.setSpacing(12)
            col_layout.setContentsMargins(0, 0, 0, 0)
            for letter in letters:
                row_widget = QWidget()
                row_layout = QHBoxLayout(row_widget)
                row_layout.setContentsMargins(0, 0, 0, 0)
                row_layout.setSpacing(8)
                letter_label = QLabel(letter)
                letter_label.setObjectName("langLetter")
                letter_label.setFixedWidth(20)
                row_layout.addWidget(letter_label, 0, Qt.AlignTop)
                for code, disp in groups[letter]:
                    btn = QPushButton(disp)
                    btn.setObjectName("langItemActive" if code == self.current_code else "langItem")
                    btn.setCursor(Qt.PointingHandCursor)
                    btn.setFlat(True)
                    btn.clicked.connect(partial(self._choose, code))
                    row_layout.addWidget(btn)
                row_layout.addStretch()
                col_layout.addWidget(row_widget)
            col_layout.addStretch()
            self.list_layout.addLayout(col_layout)
        self.list_layout.addStretch()

    def _choose(self, code):
        self.language_selected.emit(code)
        self.close()

    @staticmethod
    def _is_left_down():
        try:
            import win32api
            return bool(win32api.GetAsyncKeyState(0x01) & 0x8000)
        except Exception:
            return False

    def _check_outside_click(self):
        if not self.isVisible():
            return
        try:
            down = self._is_left_down()
            if down and not self._left_was_down:
                import win32api
                cx, cy = win32api.GetCursorPos()
                if not self.frameGeometry().contains(int(cx), int(cy)):
                    self._left_was_down = down
                    self.close()
                    return
            self._left_was_down = down
        except Exception:
            pass

    def closeEvent(self, event):
        self._outside_timer.stop()
        super().closeEvent(event)

    def keyPressEvent(self, event):
        if event.key() == Qt.Key_Escape:
            self.close()
        else:
            super().keyPressEvent(event)

    def show_below(self, anchor_widget):
        self.setFixedWidth(500)
        self.adjustSize()
        pos = anchor_widget.mapToGlobal(QPoint(0, anchor_widget.height() + 10))
        screen = QApplication.screenAt(pos) or QApplication.primaryScreen()
        if screen is not None:
            geo = screen.availableGeometry()
            if pos.x() + self.width() > geo.right() - 8:
                pos.setX(max(geo.left() + 8, geo.right() - self.width() - 8))
            if pos.y() + self.height() > geo.bottom() - 8:
                pos.setY(max(geo.top() + 8, geo.bottom() - self.height() - 8))
        self.move(pos)
        self.show()
        self.raise_()
        self._left_was_down = self._is_left_down()
        self._outside_timer.start()
        self.search_edit.setFocus()


# ---------------------------------------------------------------------------
# Selection-popup translation window
# ---------------------------------------------------------------------------
class PopupDragBar(QWidget):
    """Top strip of the selection popup: drag to move the popup window."""

    def __init__(self, popup):
        super().__init__(popup)
        self.popup = popup
        self._offset = None
        self.setObjectName("popupHeader")
        self.setSizePolicy(QSizePolicy.Expanding, QSizePolicy.Fixed)
        self.setCursor(Qt.ArrowCursor)
        self.setFixedHeight(46)

    def mousePressEvent(self, event):
        if event.button() == Qt.LeftButton:
            self._offset = event.globalPos() - self.popup.frameGeometry().topLeft()
            self.popup.start_popup_drag(event.globalPos())
            event.accept()
            return
        super().mousePressEvent(event)

    def mouseMoveEvent(self, event):
        if self._offset is not None and (event.buttons() & Qt.LeftButton):
            self.popup.move(event.globalPos() - self._offset)
            event.accept()
            return
        super().mouseMoveEvent(event)

    def mouseReleaseEvent(self, event):
        if self._offset is not None and event.button() == Qt.LeftButton:
            self._offset = None
            self.popup.end_popup_drag()
            event.accept()
            return
        super().mouseReleaseEvent(event)


class TranslatePopup(QWidget):
    WINDOW_RADIUS = 14
    translation_ready = pyqtSignal(object, str, int)
    dictionary_ready = pyqtSignal(object, str, int)

    def __init__(self, main_window):
        super().__init__(
            None,
            Qt.Tool
            | Qt.FramelessWindowHint
            | Qt.WindowStaysOnTopHint
            | Qt.NoDropShadowWindowHint,
        )
        # Opaque native window (no layered / translucent window, no graphics
        # effect): this keeps mouse hit-testing and button clicks reliable.
        self.setAttribute(Qt.WA_TranslucentBackground, False)
        self.setObjectName("translatePopup")
        self.setWindowTitle("划词翻译")
        self.main_window = main_window
        self._query = ""
        self._translated = ""
        self._src_lang = None
        self._tgt_lang = None
        self._token = 0
        self._anchor = QPoint(0, 0)
        self._translation_obj = None
        self._dict_thread = None
        self._translate_thread = None
        self._pinned = False
        self._user_moved = False
        self._drag_offset = None
        self._left_was_down = False

        # Popup work runs on daemon Python threads so closing the app can
        # never abort on a still-running QThread (e.g. a slow dictionary
        # request); results come back through queued Qt signals.
        self.translation_ready.connect(self._on_translation_result)
        self.dictionary_ready.connect(self._on_dict_result)

        # Close when the user clicks outside the popup (unless pinned).
        self._outside_timer = QTimer(self)
        self._outside_timer.setInterval(45)
        self._outside_timer.timeout.connect(self._check_outside_click)

        outer = QVBoxLayout(self)
        outer.setContentsMargins(0, 0, 0, 0)
        outer.setSpacing(0)
        self.card = QFrame()
        self.card.setObjectName("popupCard")
        outer.addWidget(self.card)

        card_layout = QVBoxLayout(self.card)
        card_layout.setContentsMargins(0, 0, 0, 0)
        card_layout.setSpacing(0)

        # ---- Header / drag area ------------------------------------------------
        self.header = PopupDragBar(self)
        header_layout = QHBoxLayout(self.header)
        header_layout.setContentsMargins(18, 10, 8, 8)
        header_layout.setSpacing(4)
        grip = QLabel("⋮⋮")
        grip.setStyleSheet(f"color: {MUTED_COLOR}; font-size: 15px; padding: 0 2px;")
        grip.setAttribute(Qt.WA_TransparentForMouseEvents, True)
        title = QLabel("划词翻译")
        title.setObjectName("cardTitle")
        title.setStyleSheet("font-size: 17px; font-weight: 600;")
        title.setAttribute(Qt.WA_TransparentForMouseEvents, True)
        self.lang_label = QLabel("")
        self.lang_label.setObjectName("subtitle")
        self.lang_label.setAttribute(Qt.WA_TransparentForMouseEvents, True)
        self.pin_btn = QPushButton()
        self.pin_btn.setObjectName("popupPinButton")
        self.pin_btn.setCheckable(True)
        self.pin_btn.setFixedSize(28, 28)
        self.pin_btn.setIcon(make_pin_icon("#6B5848", 18))
        self.pin_btn.setIconSize(QSize(18, 18))
        self.pin_btn.setCursor(Qt.PointingHandCursor)
        self.pin_btn.setToolTip("钉住小窗（常驻屏幕最前）")
        self.pin_btn.setFocusPolicy(Qt.NoFocus)
        self.pin_btn.toggled.connect(self._on_pin_toggled)
        self.close_btn = QPushButton("✕")
        self.close_btn.setObjectName("popupCloseButton")
        self.close_btn.setCursor(Qt.PointingHandCursor)
        self.close_btn.setToolTip("关闭")
        self.close_btn.setFocusPolicy(Qt.NoFocus)
        self.close_btn.clicked.connect(self.close)
        header_layout.addWidget(grip)
        header_layout.addWidget(title)
        header_layout.addWidget(self.lang_label)
        header_layout.addStretch()
        header_layout.addWidget(self.pin_btn)
        header_layout.addWidget(self.close_btn)
        card_layout.addWidget(self.header)

        # ---- Body -------------------------------------------------------------
        body = QWidget()
        body.setObjectName("popupBody")
        layout = QVBoxLayout(body)
        layout.setContentsMargins(22, 2, 22, 18)
        layout.setSpacing(10)
        card_layout.addWidget(body)

        # Original text block
        orig_row = QHBoxLayout()
        orig_row.setSpacing(10)
        orig_text_layout = QVBoxLayout()
        orig_text_layout.setSpacing(2)
        self.word_label = QLabel("")
        self.word_label.setObjectName("popupWord")
        self.word_label.setWordWrap(True)
        self.word_label.setTextInteractionFlags(Qt.TextSelectableByMouse)
        self.phonetic_label = QLabel("")
        self.phonetic_label.setObjectName("popupPhonetic")
        self.phonetic_label.setWordWrap(True)
        self.phonetic_label.hide()
        orig_text_layout.addWidget(self.word_label)
        orig_text_layout.addWidget(self.phonetic_label)
        orig_row.addLayout(orig_text_layout, 1)
        self.speak_source_btn = QPushButton("朗读")
        self.speak_source_btn.setObjectName("popupActionButton")
        self.speak_source_btn.setIcon(make_speaker_icon())
        self.speak_source_btn.setIconSize(QSize(17, 17))
        self.speak_source_btn.setCursor(Qt.PointingHandCursor)
        self.speak_source_btn.setToolTip("朗读原文")
        self.speak_source_btn.setFocusPolicy(Qt.NoFocus)
        self.speak_source_btn.clicked.connect(self._speak_source)
        orig_row.addWidget(self.speak_source_btn, 0, Qt.AlignTop)
        layout.addLayout(orig_row)

        divider = QFrame()
        divider.setObjectName("hDivider")
        layout.addWidget(divider)

        # Translation block
        self.translation_label = QLabel("")
        self.translation_label.setObjectName("popupTranslation")
        self.translation_label.setWordWrap(True)
        self.translation_label.setTextInteractionFlags(Qt.TextSelectableByMouse)
        layout.addWidget(self.translation_label)

        action_row = QHBoxLayout()
        action_row.setSpacing(8)
        self.speak_target_btn = QPushButton("朗读译文")
        self.speak_target_btn.setObjectName("popupActionButton")
        self.speak_target_btn.setIcon(make_speaker_icon())
        self.speak_target_btn.setIconSize(QSize(17, 17))
        self.speak_target_btn.setCursor(Qt.PointingHandCursor)
        self.speak_target_btn.setToolTip("朗读译文")
        self.speak_target_btn.setFocusPolicy(Qt.NoFocus)
        self.speak_target_btn.clicked.connect(self._speak_translation)
        self.copy_btn = QPushButton("复制译文")
        self.copy_btn.setObjectName("popupActionButton")
        self.copy_btn.setCursor(Qt.PointingHandCursor)
        self.copy_btn.setToolTip("复制译文")
        self.copy_btn.setFocusPolicy(Qt.NoFocus)
        self.copy_btn.setMinimumWidth(96)
        self.copy_btn.clicked.connect(self._copy_translation)
        action_row.addWidget(self.speak_target_btn)
        action_row.addWidget(self.copy_btn)
        action_row.addStretch()
        self.action_widget = QWidget()
        self.action_widget.setLayout(action_row)
        layout.addWidget(self.action_widget)

        # Mini dictionary box
        self.dict_box = QFrame()
        self.dict_box.setObjectName("popupDictBox")
        self.dict_layout = QVBoxLayout(self.dict_box)
        self.dict_layout.setContentsMargins(12, 10, 12, 10)
        self.dict_layout.setSpacing(5)
        self.dict_box.hide()
        layout.addWidget(self.dict_box)

        self.setFixedWidth(500)

    # ------------------------------------------------------------------
    @staticmethod
    def _is_left_down():
        try:
            import win32api

            return bool(win32api.GetAsyncKeyState(0x01) & 0x8000)
        except Exception:
            return False

    # ---- Dragging / pinning -------------------------------------------
    def start_popup_drag(self, global_pos):
        self._user_moved = True
        self._drag_offset = global_pos - self.frameGeometry().topLeft()

    def end_popup_drag(self):
        self._drag_offset = None
        self._clamp_current_position()

    def _on_pin_toggled(self, checked):
        self._pinned = bool(checked)
        self.pin_btn.setIcon(
            make_pin_icon(ACCENT_COLOR if self._pinned else "#6B5848", 18)
        )
        self.pin_btn.setToolTip(
            "已钉住：小窗常驻最前，点击取消"
            if self._pinned
            else "钉住小窗（常驻屏幕最前）"
        )
        if self._pinned:
            self._outside_timer.stop()
            self.raise_()
        elif self.isVisible():
            self._left_was_down = self._is_left_down()
            self._outside_timer.start()

    def _check_outside_click(self):
        if not self.isVisible() or self._pinned or self._drag_offset is not None:
            self._left_was_down = self._is_left_down()
            return
        try:
            down = self._is_left_down()
            if down and not self._left_was_down:
                # Use Qt's cursor coordinate space; Win32's GetCursorPos is in
                # a different coordinate space on scaled displays (150%, etc.)
                # and would wrongly treat clicks on popup buttons as outside.
                if not self.frameGeometry().contains(QCursor.pos()):
                    self._left_was_down = down
                    self.close()
                    return
            self._left_was_down = down
        except Exception:
            pass

    # ------------------------------------------------------------------
    def _reset_content(self):
        self.translation_label.setText("")
        self.translation_label.setStyleSheet("")
        self.phonetic_label.setText("")
        self.phonetic_label.hide()
        self._clear_dict_box()
        self.dict_box.hide()
        self._translated = ""
        self.copy_btn.setText("复制译文")

    def _clear_dict_box(self):
        while self.dict_layout.count():
            item = self.dict_layout.takeAt(0)
            widget = item.widget()
            if widget is not None:
                widget.deleteLater()

    def show_for_text(self, text, x, y):
        text = (text or "").strip()
        self._token += 1
        token = self._token
        self._anchor = QPoint(int(x), int(y))
        if not self._pinned:
            self._user_moved = False
        self._drag_offset = None
        self._reset_content()

        if not text:
            self._query = ""
            self.word_label.setStyleSheet(
                f"font-size: 14px; font-weight: 400; color: {MUTED_COLOR};"
            )
            self.word_label.setText("未检测到选中的文本或剪贴板内容")
            self.speak_source_btn.hide()
            self.lang_label.setText("")
            self.translation_label.hide()
            self.action_widget.hide()
            self.dict_box.hide()
            self._place_and_show(reposition=not self._pinned)
            return

        if len(text) > 1200:
            text = text[:1200]
        self._query = text
        display_text = text if len(text) <= 220 else text[:220] + "…"
        self.word_label.setStyleSheet("")
        self.word_label.setText(display_text)
        self.speak_source_btn.show()
        self.translation_label.show()
        self.action_widget.show()

        src_lang, tgt_lang = self.main_window.resolve_languages_for_text(text)
        self._src_lang = src_lang
        self._tgt_lang = tgt_lang
        if src_lang is not None and tgt_lang is not None:
            self.lang_label.setText(
                f"{lang_display(src_lang)} → {lang_display(tgt_lang)}"
            )
        else:
            self.lang_label.setText("")

        self._place_and_show(reposition=not self._pinned)
        self._start_translation(text, token)
        self._start_dictionary(text, token)

    def _start_translation(self, text, token):
        src_lang, tgt_lang = self._src_lang, self._tgt_lang
        if src_lang is None or tgt_lang is None:
            self.translation_label.setStyleSheet(f"color: {MUTED_COLOR};")
            self.translation_label.setText("未安装可用的语言包")
            return
        translation = src_lang.get_translation(tgt_lang)
        if translation is None and src_lang.code != "en" and tgt_lang.code != "en":
            en_lang = self.main_window.get_language_by_code("en")
            if en_lang is not None:
                translation = src_lang.get_translation(en_lang)
                if translation is not None:
                    # fall back: translate to English instead
                    self._tgt_lang = en_lang
                    self.lang_label.setText(
                        f"{lang_display(src_lang)} → {lang_display(en_lang)}"
                    )
        if translation is None:
            self.translation_label.setStyleSheet(f"color: {MUTED_COLOR};")
            self.translation_label.setText("未安装该语言对的语言包")
            return
        self.translation_label.setStyleSheet(f"color: {MUTED_COLOR};")
        self.translation_label.setText("翻译中…")
        self._translation_obj = translation

        def worker():
            try:
                result = translation.translate(text)
            except Exception:
                result = ""
            try:
                self.translation_ready.emit(result, text, token)
            except Exception:
                pass

        threading.Thread(
            target=worker, name="argos-popup-translate", daemon=True
        ).start()

    def _on_translation_result(self, result, query, token):
        if token != self._token or query != self._query:
            return
        text = result if isinstance(result, str) else ""
        self._translated = text.strip()
        self.translation_label.setStyleSheet("")
        self.translation_label.setText(self._translated or "翻译失败")
        if self._translated and self._src_lang and self._tgt_lang:
            self.main_window.add_history(
                self._query,
                self._translated,
                self._src_lang,
                self._tgt_lang,
            )
        self._place_and_show(reposition=False)

    def _start_dictionary(self, text, token):
        if len(text) > 80 or "\n" in text:
            return

        def worker():
            try:
                result = lookup_dictionary(text)
            except Exception as exc:  # pragma: no cover - defensive
                result = {"error": True, "exception": str(exc)}
            try:
                self.dictionary_ready.emit(result, text, token)
            except Exception:
                pass

        threading.Thread(
            target=worker, name="argos-popup-dict", daemon=True
        ).start()

    def _on_dict_result(self, result, query, token):
        if token != self._token or query != self._query or not isinstance(result, dict):
            return
        if result.get("error"):
            return
        us = result.get("phonetic_us") or ""
        uk = result.get("phonetic_uk") or ""
        parts = []
        if us:
            parts.append(f"美 [{us}]")
        if uk:
            parts.append(f"英 [{uk}]")
        if parts:
            self.phonetic_label.setText("    ".join(parts))
            self.phonetic_label.show()
        entries = result.get("entries") or []
        if not entries:
            self._place_and_show(reposition=False)
            return
        self._clear_dict_box()
        kind = result.get("kind")
        query_clean = (result.get("query") or self._query or "").strip()
        for entry in entries[:5]:
            word_raw = (entry.get("word") or "").strip()
            word = html.escape(word_raw)
            pos = html.escape(entry.get("pos", ""))
            meaning = html.escape(entry.get("meaning", ""))
            if len(meaning) > 110:
                meaning = meaning[:110] + "…"
            if kind == "zh":
                rich = f"<b>{word}</b> <span style='color:#9C7B5F'>{pos}</span> {meaning}"
                if word_raw and word_raw.lower() != query_clean.lower():
                    label = ClickableLabel(rich, word_raw)
                    label.setObjectName("clickablePopupEntry")
                    label.setToolTip(f"点击查看 {word_raw} 的详细释义")
                    label.clicked.connect(self._open_entry_word)
                else:
                    label = QLabel(rich)
                    label.setObjectName("popupEntry")
                    label.setTextInteractionFlags(Qt.TextSelectableByMouse)
            else:
                rich = f"<b style='color:{ACCENT_COLOR}'>{pos}</b> {meaning}"
                label = QLabel(rich)
                label.setObjectName("popupEntry")
                label.setTextInteractionFlags(Qt.TextSelectableByMouse)
            label.setTextFormat(Qt.RichText)
            label.setWordWrap(True)
            self.dict_layout.addWidget(label)
        self.dict_box.show()
        self._place_and_show(reposition=False)

    def _open_entry_word(self, word):
        """Look up a clicked dictionary headword inside the popup."""
        word = (word or "").strip()
        if not word:
            return
        self._token += 1
        token = self._token
        self._reset_content()
        self._query = word
        self.word_label.setStyleSheet("")
        self.word_label.setText(word)
        self.speak_source_btn.show()
        self.translation_label.show()
        self.action_widget.show()
        src_lang, tgt_lang = self.main_window.resolve_languages_for_text(word)
        self._src_lang, self._tgt_lang = src_lang, tgt_lang
        if src_lang is not None and tgt_lang is not None:
            self.lang_label.setText(
                f"{lang_display(src_lang)} → {lang_display(tgt_lang)}"
            )
        else:
            self.lang_label.setText("")
        self._place_and_show(reposition=False)
        self._start_translation(word, token)
        self._start_dictionary(word, token)

    def _move_near_anchor(self):
        self.layout().activate()
        self.adjustSize()
        x, y = self._anchor.x(), self._anchor.y()
        screen = QApplication.screenAt(QPoint(x, y)) or QApplication.primaryScreen()
        width, height = self.width(), self.height()
        px, py = x + 18, y + 22
        if screen is not None:
            geo = screen.availableGeometry()
            if px + width > geo.right() - 8:
                px = x - width - 14
            if py + height > geo.bottom() - 8:
                py = geo.bottom() - height - 8
            px = max(geo.left() + 8, min(px, geo.right() - width - 8))
            py = max(geo.top() + 8, py)
        self.move(px, py)

    def _clamp_current_position(self):
        screen = QApplication.screenAt(self.frameGeometry().center()) or QApplication.primaryScreen()
        if screen is None:
            return
        geo = screen.availableGeometry()
        width, height = self.width(), self.height()
        pos = self.pos()
        px = max(geo.left() + 8, min(pos.x(), geo.right() - width - 8))
        py = max(geo.top() + 8, min(pos.y(), geo.bottom() - height - 8))
        if px != pos.x() or py != pos.y():
            self.move(px, py)

    def _place_and_show(self, reposition=False):
        self.layout().activate()
        self.adjustSize()
        visible = self.isVisible()
        if visible:
            if (reposition or not self._user_moved) and not self._pinned:
                self._move_near_anchor()
            else:
                self._clamp_current_position()
        else:
            self._move_near_anchor()
        if not visible:
            self._left_was_down = self._is_left_down()
            self.show()
            self.raise_()
            self.activateWindow()
            self._left_was_down = self._is_left_down()
            if self._pinned:
                self._outside_timer.stop()
            else:
                self._outside_timer.start()

    def closeEvent(self, event):
        self._outside_timer.stop()
        self._token += 1
        self._drag_offset = None
        if self.pin_btn.isChecked():
            self.pin_btn.setChecked(False)
        super().closeEvent(event)

    def _speak_source(self):
        if self._query:
            code = self._src_lang.code if self._src_lang else None
            self.main_window.speak_text(self._query, code)

    def _speak_translation(self):
        if self._translated:
            code = self._tgt_lang.code if self._tgt_lang else None
            self.main_window.speak_text(self._translated, code)

    def _copy_translation(self):
        text = self._translated or self.translation_label.text()
        if not text or text in ("翻译中…", "翻译失败"):
            return
        QApplication.clipboard().setText(text)
        self.copy_btn.setText("已复制 ✓")
        QTimer.singleShot(1200, self._restore_copy_text)

    def _restore_copy_text(self):
        if self.isVisible():
            self.copy_btn.setText("复制译文")

    def keyPressEvent(self, event):
        if event.key() == Qt.Key_Escape:
            self.close()
        else:
            super().keyPressEvent(event)

# ---------------------------------------------------------------------------
# Main window
# ---------------------------------------------------------------------------
class DragHeader(QWidget):
    """Frameless window header: drag to move, double click to maximize."""

    def __init__(self, parent=None):
        super().__init__(parent)
        self.setObjectName("dragHeader")
        self._drag_offset = None

    @staticmethod
    def _window_is_maximized(win):
        if hasattr(win, "is_custom_maximized"):
            return win.is_custom_maximized()
        return win.isMaximized()

    def mousePressEvent(self, event):
        if event.button() == Qt.LeftButton:
            win = self.window()
            if not self._window_is_maximized(win):
                self._drag_offset = event.globalPos() - win.frameGeometry().topLeft()
                event.accept()
                return
        super().mousePressEvent(event)

    def mouseMoveEvent(self, event):
        if self._drag_offset is not None and event.buttons() & Qt.LeftButton:
            win = self.window()
            if not self._window_is_maximized(win):
                win.move(event.globalPos() - self._drag_offset)
            event.accept()
            return
        super().mouseMoveEvent(event)

    def mouseReleaseEvent(self, event):
        self._drag_offset = None
        super().mouseReleaseEvent(event)

    def mouseDoubleClickEvent(self, event):
        # Maximize button / double-click maximize intentionally disabled.
        event.accept()


class SettingsWindow(QWidget):
    """Small settings window: currently hosts the per-user autostart toggle."""

    def __init__(self, parent=None):
        super().__init__(parent, Qt.Window)
        self.setObjectName("dialogRoot")
        self.setWindowTitle("设置")
        self.setFixedSize(520, 300)
        icon_path = Path(os.path.dirname(__file__)) / "img" / "icon.png"
        if icon_path.exists():
            self.setWindowIcon(QIcon(str(icon_path)))

        layout = QVBoxLayout(self)
        layout.setContentsMargins(28, 24, 28, 24)
        layout.setSpacing(16)
        title = QLabel("设置")
        title.setObjectName("pageTitle")
        layout.addWidget(title)

        card = QFrame()
        card.setObjectName("panelCard")
        card_layout = QVBoxLayout(card)
        card_layout.setContentsMargins(22, 20, 22, 20)
        card_layout.setSpacing(10)
        self.autostart_check = QCheckBox("开机自动启动")
        self.autostart_check.setCursor(Qt.PointingHandCursor)
        self.autostart_check.toggled.connect(self._on_autostart_toggled)
        desc = QLabel("登录 Windows 后自动打开 Argos 翻译；仅写入当前用户启动项，不安装后台服务。")
        desc.setObjectName("tipText")
        desc.setWordWrap(True)
        card_layout.addWidget(self.autostart_check)
        card_layout.addWidget(desc)
        card_layout.addStretch()
        layout.addWidget(card, 1)

        footer = QHBoxLayout()
        footer.addStretch()
        close_btn = QPushButton("完成")
        close_btn.setObjectName("primaryButton")
        close_btn.setCursor(Qt.PointingHandCursor)
        close_btn.clicked.connect(self.close)
        footer.addWidget(close_btn)
        layout.addLayout(footer)
        self.reload()

    def reload(self):
        self.autostart_check.blockSignals(True)
        self.autostart_check.setChecked(is_autostart_enabled())
        self.autostart_check.blockSignals(False)

    def showEvent(self, event):
        self.reload()
        super().showEvent(event)

    def _on_autostart_toggled(self, checked):
        if set_autostart(bool(checked)):
            self.reload()
            return
        self.autostart_check.blockSignals(True)
        self.autostart_check.setChecked(is_autostart_enabled())
        self.autostart_check.blockSignals(False)
        _show_chinese_box(
            self,
            "设置失败",
            "无法修改开机启动项，请检查当前用户权限后重试。",
            QMessageBox.Warning,
        )


class GUIWindow(QMainWindow):
    SHOW_LOADING_THRESHOLD = 300
    MAX_HISTORY = 100
    HISTORY_FILE = Path.home() / ".argos-translate" / "gui_history.json"
    main_dictionary_ready = pyqtSignal(object, str)

    def __init__(self):
        super().__init__()

        self.setWindowFlags(Qt.Window | Qt.FramelessWindowHint)
        self.setWindowTitle("Argos 翻译")
        self.setMinimumSize(980, 760)
        self.resize(1140, 920)
        icon_path = Path(os.path.dirname(__file__)) / "img" / "icon.png"
        if icon_path.exists():
            self.setWindowIcon(QIcon(str(icon_path)))

        self.worker_thread = None
        self.queued_translation = None
        self.languages = []
        self.source_lang = None
        self.target_lang = None
        self.speech = SpeechEngine()
        self._lang_popup = None
        self._last_mouse_trigger = 0.0
        self._pending_trigger_pos = None
        self._clip_seq_before = 0
        self._last_popup_query = ""
        self._maximized = False
        self.auto_detect = True
        self._manual_target = False
        self._last_detected_code = None
        self.packages_window = None
        self._settings_window = None
        self._force_quit = False
        self._tray_icon = None
        self._tray_message_shown = False

        # Debounce timers
        self.debounce_timer = QTimer(self)
        self.debounce_timer.setSingleShot(True)
        self.debounce_timer.setInterval(450)
        self.debounce_timer.timeout.connect(self.translate)

        self.dict_timer = QTimer(self)
        self.dict_timer.setSingleShot(True)
        self.dict_timer.setInterval(550)
        self.dict_timer.timeout.connect(self.lookup_current_dictionary)

        # History
        self.history = []
        self.load_history()

        self._build_ui()
        self.popup = TranslatePopup(self)
        self._popup_thread = None
        self._setup_tray_icon()
        self.main_dictionary_ready.connect(self._on_main_dict_result)

        self.load_languages()
        self.refresh_history()
        self.update_bottom_page("")

    # ------------------------------------------------------------------
    def is_custom_maximized(self):
        return bool(getattr(self, "_maximized", False))

    def toggle_maximize(self):
        # Kept for backwards compatibility; maximize UI has been removed.
        return

    # ------------------------------------------------------------------
    # UI construction
    # ------------------------------------------------------------------
    def _build_ui(self):
        root = QWidget()
        root.setObjectName("root")
        self.setCentralWidget(root)

        window_layout = QVBoxLayout(root)
        window_layout.setContentsMargins(34, 18, 34, 26)
        window_layout.setSpacing(16)

        # ---- Header (also acts as the frameless window title bar) ----
        header_widget = DragHeader()
        header_layout = QHBoxLayout(header_widget)
        header_layout.setContentsMargins(0, 0, 0, 0)
        header_layout.setSpacing(12)
        logo = QLabel("译")
        logo.setObjectName("logoBadge")
        logo.setFixedSize(50, 50)
        logo.setAlignment(Qt.AlignCenter)
        logo.setAttribute(Qt.WA_TransparentForMouseEvents, True)

        self.manage_packages_button = QPushButton("语言包管理")
        self.manage_packages_button.setObjectName("ghostButton")
        self.manage_packages_button.setCursor(Qt.PointingHandCursor)
        self.manage_packages_button.clicked.connect(self.manage_packages_action_triggered)
        self.settings_button = QPushButton("设置")
        self.settings_button.setObjectName("ghostButton")
        self.settings_button.setCursor(Qt.PointingHandCursor)
        self.settings_button.clicked.connect(self.show_settings)
        self.about_button = QPushButton("关于")
        self.about_button.setObjectName("ghostButton")
        self.about_button.setCursor(Qt.PointingHandCursor)
        self.about_button.clicked.connect(self.about_action_triggered)

        self.min_button = QPushButton("—")
        self.min_button.setObjectName("windowButton")
        self.min_button.setCursor(Qt.PointingHandCursor)
        self.min_button.setToolTip("最小化")
        self.min_button.clicked.connect(self.showMinimized)
        self.close_button = QPushButton("✕")
        self.close_button.setObjectName("windowCloseButton")
        self.close_button.setCursor(Qt.PointingHandCursor)
        self.close_button.setToolTip("关闭到托盘（划词翻译继续运行）")
        self.close_button.clicked.connect(self.close)

        header_layout.addWidget(logo)
        header_layout.addStretch()
        header_layout.addWidget(self.manage_packages_button)
        header_layout.addWidget(self.settings_button)
        header_layout.addWidget(self.about_button)
        header_layout.addSpacing(6)
        header_layout.addWidget(self.min_button)
        header_layout.addWidget(self.close_button)
        window_layout.addWidget(header_widget)

        # ---- Translator card ----
        card = QFrame()
        card.setObjectName("card")
        card_layout = QVBoxLayout(card)
        card_layout.setContentsMargins(26, 18, 26, 16)
        card_layout.setSpacing(10)

        # Language bar
        lang_row = QHBoxLayout()
        lang_row.setSpacing(6)
        self.source_pill = QPushButton("自动检测 ▾")
        self.source_pill.setObjectName("langPill")
        self.source_pill.setCursor(Qt.PointingHandCursor)
        self.source_pill.clicked.connect(
            lambda: self.open_language_popup(self.source_pill, True)
        )
        self.swap_button = QPushButton("⇄")
        self.swap_button.setObjectName("swapButton")
        self.swap_button.setCursor(Qt.PointingHandCursor)
        self.swap_button.setToolTip("交换源语言和目标语言")
        self.swap_button.clicked.connect(self.swap_languages)
        self.target_pill = QPushButton("英语 ▾")
        self.target_pill.setObjectName("langPill")
        self.target_pill.setCursor(Qt.PointingHandCursor)
        self.target_pill.clicked.connect(
            lambda: self.open_language_popup(self.target_pill, False)
        )
        lang_row.addWidget(self.source_pill)
        lang_row.addWidget(self.swap_button)
        lang_row.addWidget(self.target_pill)
        lang_row.addStretch()
        card_layout.addLayout(lang_row)

        # Text panels
        body_layout = QHBoxLayout()
        body_layout.setSpacing(24)

        # Left: source
        source_col = QVBoxLayout()
        source_col.setSpacing(10)
        self.left_textEdit = QTextEdit()
        self.left_textEdit.setObjectName("sourceEdit")
        self.left_textEdit.setFrameShape(QFrame.NoFrame)
        self.left_textEdit.setAcceptRichText(False)
        self.left_textEdit.setPlaceholderText("请输入您要翻译的文字或网址")
        self.left_textEdit.setMinimumHeight(210)
        self.left_textEdit.textChanged.connect(self.on_input_changed)
        source_col.addWidget(self.left_textEdit, 1)

        source_bottom = QHBoxLayout()
        source_bottom.setSpacing(8)
        self.speak_source_button = QPushButton()
        self.speak_source_button.setObjectName("iconButton")
        self.speak_source_button.setIcon(make_speaker_icon())
        self.speak_source_button.setIconSize(QSize(20, 20))
        self.speak_source_button.setCursor(Qt.PointingHandCursor)
        self.speak_source_button.setToolTip("朗读原文")
        self.speak_source_button.clicked.connect(self.speak_source)
        self.char_count_label = QLabel("0/5000")
        self.char_count_label.setObjectName("counterLabel")
        self.clear_input_button = QPushButton("✕")
        self.clear_input_button.setObjectName("iconButton")
        self.clear_input_button.setCursor(Qt.PointingHandCursor)
        self.clear_input_button.setToolTip("清空输入")
        self.clear_input_button.clicked.connect(self.clear_input)
        source_bottom.addWidget(self.speak_source_button)
        source_bottom.addStretch()
        source_bottom.addWidget(self.char_count_label)
        source_bottom.addWidget(self.clear_input_button)
        source_col.addLayout(source_bottom)

        divider = QFrame()
        divider.setObjectName("vDivider")

        # Right: target
        target_col = QVBoxLayout()
        target_col.setSpacing(10)
        self.right_textEdit = QTextEdit()
        self.right_textEdit.setObjectName("targetEdit")
        self.right_textEdit.setFrameShape(QFrame.NoFrame)
        self.right_textEdit.setReadOnly(True)
        self.right_textEdit.setPlaceholderText("译文将显示在这里…")
        self.right_textEdit.setMinimumHeight(210)
        target_col.addWidget(self.right_textEdit, 1)

        target_bottom = QHBoxLayout()
        target_bottom.setSpacing(8)
        self.speak_target_button = QPushButton()
        self.speak_target_button.setObjectName("iconButton")
        self.speak_target_button.setIcon(make_speaker_icon())
        self.speak_target_button.setIconSize(QSize(20, 20))
        self.speak_target_button.setCursor(Qt.PointingHandCursor)
        self.speak_target_button.setToolTip("朗读译文")
        self.speak_target_button.clicked.connect(self.speak_target)
        self.copy_output_button = QPushButton("复制")
        self.copy_output_button.setObjectName("pillButton")
        self.copy_output_button.setCursor(Qt.PointingHandCursor)
        self.copy_output_button.clicked.connect(self.copy_output)
        target_bottom.addWidget(self.speak_target_button)
        target_bottom.addWidget(self.copy_output_button)
        target_bottom.addStretch()
        target_col.addLayout(target_bottom)

        body_layout.addLayout(source_col, 1)
        body_layout.addWidget(divider)
        body_layout.addLayout(target_col, 1)
        card_layout.addLayout(body_layout)
        window_layout.addWidget(card)

        # ---- Bottom area: dictionary / history card ----
        info_card = QFrame()
        info_card.setObjectName("panelCard")
        info_card.setMinimumHeight(270)
        info_layout = QVBoxLayout(info_card)
        info_layout.setContentsMargins(20, 16, 20, 16)
        info_layout.setSpacing(10)

        info_header = QHBoxLayout()
        info_header.setSpacing(8)
        self.info_title_label = QLabel("翻译历史")
        self.info_title_label.setObjectName("cardTitle")
        self.info_count_label = QLabel("")
        self.info_count_label.setObjectName("subtitle")
        self.clear_history_button = QPushButton("清空")
        self.clear_history_button.setObjectName("linkButton")
        self.clear_history_button.setCursor(Qt.PointingHandCursor)
        self.clear_history_button.clicked.connect(self.clear_history)
        info_header.addWidget(self.info_title_label)
        info_header.addWidget(self.info_count_label)
        info_header.addStretch()
        info_header.addWidget(self.clear_history_button)
        info_layout.addLayout(info_header)

        self.info_stack = QStackedWidget()
        self.info_stack.setObjectName("infoStack")

        # History page
        history_page = QWidget()
        history_page_layout = QVBoxLayout(history_page)
        history_page_layout.setContentsMargins(0, 0, 0, 0)
        history_scroll = QScrollArea()
        history_scroll.setWidgetResizable(True)
        history_scroll.setFrameShape(QFrame.NoFrame)
        history_scroll.setHorizontalScrollBarPolicy(Qt.ScrollBarAlwaysOff)
        self.history_container = QWidget()
        self.history_layout = FlowLayout(self.history_container, margin=0, hspacing=8, vspacing=8)
        history_scroll.setWidget(self.history_container)
        history_page_layout.addWidget(history_scroll)
        self.info_stack.addWidget(history_page)

        # Dictionary page
        dict_page = QWidget()
        dict_page_layout = QVBoxLayout(dict_page)
        dict_page_layout.setContentsMargins(0, 0, 0, 0)
        dict_scroll = QScrollArea()
        dict_scroll.setWidgetResizable(True)
        dict_scroll.setFrameShape(QFrame.NoFrame)
        dict_scroll.setHorizontalScrollBarPolicy(Qt.ScrollBarAlwaysOff)
        dict_container = QWidget()
        dict_container_layout = QVBoxLayout(dict_container)
        dict_container_layout.setContentsMargins(0, 0, 4, 0)
        dict_container_layout.setSpacing(6)
        self.dict_word_label = QLabel("")
        self.dict_word_label.setObjectName("dictWord")
        self.dict_word_label.setWordWrap(True)
        self.dict_word_label.setTextInteractionFlags(Qt.TextSelectableByMouse)
        self.dict_phonetic_label = QLabel("")
        self.dict_phonetic_label.setObjectName("dictPhonetic")
        self.dict_phonetic_label.setWordWrap(True)
        self.dict_status_label = QLabel("")
        self.dict_status_label.setObjectName("dictStatus")
        self.dict_status_label.setWordWrap(True)
        self.dict_entries_container = QWidget()
        self.dict_entries_layout = QVBoxLayout(self.dict_entries_container)
        self.dict_entries_layout.setContentsMargins(0, 4, 0, 0)
        self.dict_entries_layout.setSpacing(8)
        dict_container_layout.addWidget(self.dict_word_label)
        dict_container_layout.addWidget(self.dict_phonetic_label)
        dict_container_layout.addWidget(self.dict_status_label)
        dict_container_layout.addWidget(self.dict_entries_container)
        dict_container_layout.addStretch()
        dict_scroll.setWidget(dict_container)
        dict_page_layout.addWidget(dict_scroll)
        self.info_stack.addWidget(dict_page)
        self.dict_page = dict_page
        self.history_page = history_page

        info_layout.addWidget(self.info_stack, 1)
        window_layout.addWidget(info_card, 1)

    # ------------------------------------------------------------------
    # Languages
    # ------------------------------------------------------------------
    def lang_pairs(self):
        return [(lang.code, lang_display(lang)) for lang in self.languages]

    def get_language_by_code(self, code):
        for lang in self.languages:
            if lang.code == code:
                return lang
        return None

    def resolve_languages_for_text(self, text):
        """Pick a sensible language pair for selected/pasted text automatically."""
        src_code = detect_language_code(text) or "en"
        src_lang = self.get_language_by_code(src_code)
        if src_lang is None and self.languages:
            src_lang = self.get_language_by_code("en") or self.source_lang or self.languages[0]
        if src_lang is None:
            return None, None
        target_code = "en" if src_lang.code in ("zh", "zt") else "zh"
        tgt_lang = self.get_language_by_code(target_code)
        if tgt_lang is None or tgt_lang.code == src_lang.code:
            tgt_lang = next(
                (lang for lang in self.languages if lang.code != src_lang.code), None
            )
        return src_lang, tgt_lang

    def _default_target_for_source(self, src_code):
        base = (src_code or "").split("_", 1)[0]
        wanted = "en" if base in ("zh", "zt", "ja", "ko") else "zh"
        tgt = self.get_language_by_code(wanted)
        if tgt is not None and (self.source_lang is None or tgt.code != self.source_lang.code):
            return tgt
        return next(
            (
                lang for lang in self.languages
                if self.source_lang is None or lang.code != self.source_lang.code
            ),
            None,
        )

    def _apply_auto_languages(self, text):
        code = detect_language_code(text)
        if not code:
            return False
        src = self.get_language_by_code(code)
        if src is None:
            return False
        changed = code != self._last_detected_code
        self.source_lang = src
        if changed or not self._manual_target:
            tgt = self._default_target_for_source(code)
            if tgt is not None:
                self.target_lang = tgt
        if changed:
            self._last_detected_code = code
            self._manual_target = False
        return True

    def open_language_popup(self, anchor_widget, is_source):
        languages = self.lang_pairs()
        if is_source:
            languages = [("__auto__", "自动检测")] + languages
            current = "__auto__" if self.auto_detect else (
                self.source_lang.code if self.source_lang else ""
            )
        else:
            current = self.target_lang.code if self.target_lang else ""
        popup = LanguagePopup(languages, current, self)
        if is_source:
            popup.language_selected.connect(self.set_source_language)
        else:
            popup.language_selected.connect(self.set_target_language)
        popup.show_below(anchor_widget)
        self._lang_popup = popup

    def _update_language_pills(self):
        if self.auto_detect:
            self.source_pill.setText("自动检测 ▾")
        elif self.source_lang is not None:
            self.source_pill.setText(f"{lang_display(self.source_lang)} ▾")
        else:
            self.source_pill.setText("选择语言 ▾")
        if self.target_lang is not None:
            self.target_pill.setText(f"{lang_display(self.target_lang)} ▾")
        else:
            self.target_pill.setText("选择语言 ▾")

    def set_source_language(self, code):
        if code == "__auto__":
            self.auto_detect = True
            self._manual_target = False
            self._last_detected_code = None
            self._apply_auto_languages(self.left_textEdit.toPlainText())
            self._update_language_pills()
            self.debounce_timer.stop()
            self.translate()
            return
        lang = self.get_language_by_code(code)
        if lang is None or (
            not self.auto_detect
            and self.source_lang
            and lang.code == self.source_lang.code
        ):
            return
        self.auto_detect = False
        self._last_detected_code = None
        if self.target_lang and lang.code == self.target_lang.code:
            old_source = self.source_lang
            self.source_lang = lang
            self.target_lang = old_source
        else:
            self.source_lang = lang
        self._manual_target = False
        self._update_language_pills()
        self.debounce_timer.stop()
        self.translate()

    def set_target_language(self, code):
        if code == "__auto__":
            return
        lang = self.get_language_by_code(code)
        if lang is None or (self.target_lang and lang.code == self.target_lang.code):
            return
        if self.source_lang and lang.code == self.source_lang.code:
            old_target = self.target_lang
            self.target_lang = lang
            self.source_lang = old_target
            self.auto_detect = False
            self._last_detected_code = None
            self._manual_target = False
        else:
            self.target_lang = lang
            if self.auto_detect:
                self._manual_target = True
        self._update_language_pills()
        self.debounce_timer.stop()
        self.translate()

    def swap_languages(self):
        if self.source_lang is None or self.target_lang is None:
            return
        if self.auto_detect:
            self.auto_detect = False
            self._last_detected_code = None
        self._manual_target = False
        self.source_lang, self.target_lang = self.target_lang, self.source_lang
        self._update_language_pills()
        self.debounce_timer.stop()
        self.translate()

    def load_languages(self):
        self.languages = translate.load_installed_languages()
        codes = [lang.code for lang in self.languages]

        src_code = self.source_lang.code if self.source_lang and self.source_lang.code in codes else None
        tgt_code = self.target_lang.code if self.target_lang and self.target_lang.code in codes else None
        if src_code is None:
            src_code = "zh" if "zh" in codes else ("en" if "en" in codes else (codes[0] if codes else None))
        if tgt_code is None:
            if "en" in codes and src_code != "en":
                tgt_code = "en"
            elif "zh" in codes and src_code != "zh":
                tgt_code = "zh"
            else:
                tgt_code = next((c for c in codes if c != src_code), None)

        self.source_lang = self.get_language_by_code(src_code) if src_code else None
        self.target_lang = self.get_language_by_code(tgt_code) if tgt_code else None
        if self.auto_detect:
            self._last_detected_code = None
            self._apply_auto_languages(self.left_textEdit.toPlainText())
        self._update_language_pills()
        self.translate()

    # ------------------------------------------------------------------
    # History
    # ------------------------------------------------------------------
    @staticmethod
    def _today_prefix():
        return datetime.now().strftime("%Y-%m-%d")

    def _prune_history_today(self, save=False):
        prefix = self._today_prefix()
        kept = [
            h for h in self.history
            if isinstance(h, dict) and str(h.get("time", "")).startswith(prefix)
        ]
        changed = len(kept) != len(self.history)
        self.history = kept
        if changed and save:
            self.save_history()
        return changed

    def load_history(self):
        changed = False
        try:
            with open(self.HISTORY_FILE, "r", encoding="utf-8") as f:
                data = json.load(f)
            if isinstance(data, list):
                raw = [h for h in data if isinstance(h, dict)]
                self.history = raw
                changed = self._prune_history_today(save=False)
            else:
                self.history = []
                changed = True
        except Exception:
            self.history = []
        if changed:
            self.save_history()

    def save_history(self):
        try:
            self.HISTORY_FILE.parent.mkdir(parents=True, exist_ok=True)
            with open(self.HISTORY_FILE, "w", encoding="utf-8") as f:
                json.dump(self.history, f, ensure_ascii=False, indent=2)
        except Exception as e:  # pragma: no cover
            error(e)

    def add_history(self, input_text, output_text, src_lang, tgt_lang):
        input_text = input_text.strip()
        if not input_text or src_lang is None or tgt_lang is None:
            return
        self._prune_history_today(save=False)
        entry = {
            "input": input_text,
            "output": output_text.strip(),
            "from": src_lang.name,
            "to": tgt_lang.name,
            "from_code": src_lang.code,
            "to_code": tgt_lang.code,
            "time": datetime.now().strftime("%Y-%m-%d %H:%M"),
        }
        self.history = [
            h
            for h in self.history
            if not (
                h.get("input") == entry["input"]
                and (h.get("from") == entry["from"] or h.get("from_code") == src_lang.code)
                and (h.get("to") == entry["to"] or h.get("to_code") == tgt_lang.code)
            )
        ]
        self.history.insert(0, entry)
        self.history = self.history[: self.MAX_HISTORY]
        self.save_history()
        self.refresh_history()

    def refresh_history(self):
        self._prune_history_today(save=True)
        while self.history_layout.count():
            item = self.history_layout.takeAt(0)
            widget = item.widget()
            if widget is not None:
                widget.deleteLater()
        if not self.history:
            empty_label = QLabel("还没有翻译记录，输入一段文字开始翻译吧。")
            empty_label.setObjectName("dictStatus")
            self.history_layout.addWidget(empty_label)
        else:
            for entry in self.history:
                text = entry.get("input", "").strip()
                if not text:
                    continue
                display = text.replace("\n", " ")
                if len(display) > 18:
                    display = display[:18] + "…"
                chip = QPushButton(display)
                chip.setObjectName("historyChip")
                chip.setCursor(Qt.PointingHandCursor)
                chip.setToolTip(text)
                chip.clicked.connect(partial(self.apply_history_entry, entry))
                self.history_layout.addWidget(chip)
        self._update_history_header()

    def _update_history_header(self):
        on_history = self.info_stack.currentWidget() is self.history_page
        has_history = any(h.get("input", "").strip() for h in self.history)
        if on_history:
            self.info_title_label.setText("翻译历史")
            self.info_count_label.setText(f"{len(self.history)} 条" if has_history else "")
        self.clear_history_button.setVisible(on_history and has_history)

    def apply_history_entry(self, entry):
        from_code = entry.get("from_code")
        to_code = entry.get("to_code")
        if not from_code:
            for lang in self.languages:
                if lang.name == entry.get("from"):
                    from_code = lang.code
                    break
        if not to_code:
            for lang in self.languages:
                if lang.name == entry.get("to"):
                    to_code = lang.code
                    break
        src_lang = self.get_language_by_code(from_code) if from_code else None
        tgt_lang = self.get_language_by_code(to_code) if to_code else None
        self.auto_detect = False
        self._last_detected_code = None
        self._manual_target = False
        if src_lang is not None:
            self.source_lang = src_lang
        if tgt_lang is not None:
            self.target_lang = tgt_lang
        self._update_language_pills()
        self.debounce_timer.stop()
        self.left_textEdit.setPlainText(entry.get("input", ""))
        output = entry.get("output", "")
        if output:
            self.right_textEdit.setPlainText(output)

    def clear_history(self):
        if not self.history:
            return
        reply = QMessageBox.question(
            self,
            "清空历史",
            "确定要清空全部翻译历史吗？",
            QMessageBox.Yes | QMessageBox.No,
            QMessageBox.No,
        )
        if reply == QMessageBox.Yes:
            self.history = []
            self.save_history()
            self.refresh_history()
            self.update_bottom_page(self.left_textEdit.toPlainText())

    # ------------------------------------------------------------------
    # Input / bottom panel switching
    # ------------------------------------------------------------------
    def update_bottom_page(self, text):
        if text.strip():
            self.info_stack.setCurrentWidget(self.dict_page)
            self.info_title_label.setText("词典释义")
            self.info_count_label.setText("")
            self.clear_history_button.setVisible(False)
        else:
            self.info_stack.setCurrentWidget(self.history_page)
            self._update_history_header()

    def on_input_changed(self):
        text = self.left_textEdit.toPlainText()
        if len(text) > 5000:
            text = text[:5000]
            self.left_textEdit.blockSignals(True)
            self.left_textEdit.setPlainText(text)
            self.left_textEdit.blockSignals(False)
        self.char_count_label.setText(f"{len(text)}/5000")
        if self.auto_detect and text.strip():
            self._apply_auto_languages(text)
            self._update_language_pills()
        self.update_bottom_page(text)
        if text.strip():
            self.set_dict_loading(text)
            self.dict_timer.start()
        else:
            self.dict_timer.stop()
        self.debounce_timer.start()

    def clear_input(self):
        self.left_textEdit.clear()

    def copy_output(self):
        text = self.right_textEdit.toPlainText().strip()
        if text:
            QApplication.clipboard().setText(text)
            self.copy_output_button.setText("已复制 ✓")
            QTimer.singleShot(1200, self._restore_copy_button)

    def _restore_copy_button(self):
        self.copy_output_button.setText("复制")

    # ------------------------------------------------------------------
    # Speech
    # ------------------------------------------------------------------
    def speak_text(self, text, lang_code=None):
        text = (text or "").strip()
        if not text:
            return
        ok = self.speech.speak(text, lang_code)
        if not ok:
            QToolTip.showText(QCursor.pos(), "朗读不可用（未检测到可用语音）")

    def speak_source(self):
        text = self.left_textEdit.toPlainText().strip()
        code = self.source_lang.code if self.source_lang else None
        self.speak_text(text, code)

    def speak_target(self):
        text = self.right_textEdit.toPlainText().strip()
        code = self.target_lang.code if self.target_lang else None
        self.speak_text(text, code)

    # ------------------------------------------------------------------
    # Dictionary panel
    # ------------------------------------------------------------------
    def _clear_dict_entries(self):
        while self.dict_entries_layout.count():
            item = self.dict_entries_layout.takeAt(0)
            widget = item.widget()
            if widget is not None:
                widget.deleteLater()

    def set_dict_loading(self, text):
        query = text.strip()
        self._clear_dict_entries()
        self.dict_word_label.setText(query)
        self.dict_word_label.show()
        self.dict_phonetic_label.hide()
        self.dict_phonetic_label.setText("")
        self.dict_status_label.setText("正在查询词典释义…")
        self.dict_status_label.show()

    def lookup_current_dictionary(self):
        query = self.left_textEdit.toPlainText().strip()
        if not query:
            return

        def worker():
            try:
                result = lookup_dictionary(query)
            except Exception as exc:  # pragma: no cover - defensive
                result = {"error": True, "exception": str(exc)}
            try:
                self.main_dictionary_ready.emit(result, query)
            except Exception:
                pass

        threading.Thread(
            target=worker, name="argos-main-dict", daemon=True
        ).start()

    def _on_main_dict_result(self, result, query):
        if query != self.left_textEdit.toPlainText().strip():
            return
        if not isinstance(result, dict):
            return
        self.render_dictionary(result)

    def render_dictionary(self, result):
        self._clear_dict_entries()
        if result.get("error"):
            self.dict_word_label.hide()
            self.dict_phonetic_label.hide()
            self.dict_status_label.setText("词典查询失败，请检查网络连接后重试。")
            self.dict_status_label.show()
            return

        query = result.get("query") or self.left_textEdit.toPlainText().strip()
        entries = result.get("entries") or []
        self.dict_word_label.setText(result.get("headword") or query)
        self.dict_word_label.show()

        us = result.get("phonetic_us") or ""
        uk = result.get("phonetic_uk") or ""
        parts = []
        if us:
            parts.append(f"美 [{us}]")
        if uk:
            parts.append(f"英 [{uk}]")
        if parts:
            self.dict_phonetic_label.setText("    ".join(parts))
            self.dict_phonetic_label.show()
        else:
            self.dict_phonetic_label.hide()

        if not entries:
            self.dict_status_label.setText("未找到词典释义，试试输入单个单词或短词。")
            self.dict_status_label.show()
            return

        self.dict_status_label.hide()
        kind = result.get("kind")
        query_clean = (query or "").strip()
        for entry in entries[:12]:
            word_raw = (entry.get("word") or "").strip()
            word = html.escape(word_raw)
            pos = html.escape(entry.get("pos", ""))
            meaning = html.escape(entry.get("meaning", ""))
            if kind == "zh":
                rich = (
                    f"<b style='font-size:17px;color:{TEXT_COLOR}'>{word}</b> "
                    f"<span style='color:#9C7B5F'>{pos}</span> "
                    f"<span style='color:#4A3D33'>{meaning}</span>"
                )
                if word_raw and word_raw.lower() != query_clean.lower():
                    label = ClickableLabel(rich, word_raw)
                    label.setObjectName("clickableEntry")
                    label.setToolTip(f"点击查看 {word_raw} 的释义")
                    label.clicked.connect(self.open_dictionary_word)
                else:
                    label = QLabel(rich)
                    label.setObjectName("dictEntry")
                    label.setTextInteractionFlags(Qt.TextSelectableByMouse)
            else:
                rich = (
                    f"<b style='color:{ACCENT_COLOR}'>{pos}</b> "
                    f"<span style='color:#4A3D33'>{meaning}</span>"
                )
                label = QLabel(rich)
                label.setObjectName("dictEntry")
                label.setTextInteractionFlags(Qt.TextSelectableByMouse)
            label.setTextFormat(Qt.RichText)
            label.setWordWrap(True)
            self.dict_entries_layout.addWidget(label)

    def open_dictionary_word(self, word):
        """Switch the main translator to a clicked dictionary headword."""
        word = (word or "").strip()
        if not word:
            return
        if word.lower() == self.left_textEdit.toPlainText().strip().lower():
            return
        src_lang, tgt_lang = self.resolve_languages_for_text(word)
        self.auto_detect = False
        self._last_detected_code = None
        self._manual_target = False
        if src_lang is not None:
            self.source_lang = src_lang
        if tgt_lang is not None:
            self.target_lang = tgt_lang
        self._update_language_pills()
        self.debounce_timer.stop()
        self.dict_timer.stop()
        self.left_textEdit.setPlainText(word)
        cursor = self.left_textEdit.textCursor()
        cursor.movePosition(QTextCursor.End)
        self.left_textEdit.setTextCursor(cursor)

    # ------------------------------------------------------------------
    # Translation
    # ------------------------------------------------------------------
    def on_translation_result(self, translated_text, input_text, from_code, to_code):
        if input_text != self.left_textEdit.toPlainText():
            return
        if self.source_lang is None or self.target_lang is None:
            return
        if from_code != self.source_lang.code or to_code != self.target_lang.code:
            return
        self.right_textEdit.setPlainText(translated_text)
        self.add_history(input_text, translated_text, self.source_lang, self.target_lang)

    def show_loading_text(self, text):
        self.right_textEdit.setPlainText(text)

    def handle_worker_thread_finished(self):
        self.worker_thread = None
        if self.queued_translation is not None:
            self.worker_thread = self.queued_translation
            self.worker_thread.start()
            self.queued_translation = None

    def translate(self):
        """Try to translate based on languages selected."""
        if len(self.languages) < 1 or self.source_lang is None or self.target_lang is None:
            return
        input_text = self.left_textEdit.toPlainText()
        if not input_text.strip():
            self.right_textEdit.clear()
            return
        translation = self.source_lang.get_translation(self.target_lang)
        if translation:
            bound_translation_function = partial(translation.translate, input_text)
            show_loading_message = len(input_text) > self.SHOW_LOADING_THRESHOLD
            new_worker_thread = TranslationThread(
                bound_translation_function,
                show_loading_message,
                input_text,
                self.source_lang.code,
                self.target_lang.code,
            )
            new_worker_thread.send_text_update.connect(self.show_loading_text)
            new_worker_thread.send_result.connect(self.on_translation_result)
            new_worker_thread.finished.connect(self.handle_worker_thread_finished)
            if self.worker_thread is None:
                self.worker_thread = new_worker_thread
                self.worker_thread.start()
            else:
                self.queued_translation = new_worker_thread
        else:
            error("No translation available for this language pair")
            self.right_textEdit.setPlainText(
                "未安装该语言对的语言包，请点击右上角「语言包管理」安装。"
            )

    # ------------------------------------------------------------------
    # Selection popup via global mouse hook
    # ------------------------------------------------------------------
    def _selected_text_in_app(self):
        widget = QApplication.focusWidget()
        if widget is None:
            return ""
        try:
            if isinstance(widget, QTextEdit):
                return widget.textCursor().selectedText().replace("\u2029", "\n")
            if isinstance(widget, QLineEdit):
                return widget.selectedText()
        except Exception:
            pass
        return ""

    @staticmethod
    def _read_clipboard_text():
        """Read clipboard text through Win32 without blocking on Qt clipboard."""
        try:
            import win32clipboard
            import win32con

            for attempt in range(3):
                try:
                    win32clipboard.OpenClipboard()
                    try:
                        if win32clipboard.IsClipboardFormatAvailable(win32con.CF_UNICODETEXT):
                            return str(win32clipboard.GetClipboardData(win32con.CF_UNICODETEXT) or "")
                        return ""
                    finally:
                        win32clipboard.CloseClipboard()
                except Exception:
                    if attempt < 2:
                        time.sleep(0.01)
        except Exception:
            pass
        return ""

    def handle_mouse_long_press(self, x=0, y=0):
        """Called on the GUI thread after the forward side button is long-pressed."""
        now = time.monotonic()
        if now - self._last_mouse_trigger < 0.35:
            return
        self._last_mouse_trigger = now
        self._popup_trigger_token = getattr(self, "_popup_trigger_token", 0) + 1
        token = self._popup_trigger_token

        # The native helper is not DPI-aware; its coordinates live in a
        # different space on scaled displays.  Qt's QCursor.pos() is always in
        # the same coordinate space as the popup and its screen geometry.
        cursor = QCursor.pos()
        ax, ay = int(cursor.x()), int(cursor.y())

        try:
            import win32gui
            import win32process

            hwnd = win32gui.GetForegroundWindow()
            _, fg_pid = win32process.GetWindowThreadProcessId(hwnd)
        except Exception:
            fg_pid = 0

        # Only use our own widget selection when our window is foreground;
        # otherwise a stale selection in our app would override the text the
        # user selected in another program.
        local_selection = (
            self._selected_text_in_app().strip() if fg_pid == os.getpid() else ""
        )
        if local_selection:
            self._show_popup_with_text(local_selection, ax, ay)
            return

        # Even when our own app is foreground without a widget selection, do
        # not immediately reuse the clipboard (that caused the previous popup
        # word to reappear).  Try capturing the current selection first; the
        # clipboard fallback below handles the "copy a word then long-press"
        # workflow.
        self._pending_trigger_pos = (ax, ay)
        try:
            self._clip_seq_before = ctypes.windll.user32.GetClipboardSequenceNumber()
        except Exception:
            self._clip_seq_before = 0
        self._clip_copy_round = 0
        self._send_copy_keys_async(use_insert=False)
        QTimer.singleShot(180, lambda: self._poll_clipboard_for_popup(0, token))

    @staticmethod
    def _send_copy_keys_async(use_insert=False):
        """Send Ctrl+C (or Ctrl+Insert) from a worker thread.

        Scan codes are supplied alongside virtual-key codes because some
        browsers/editors ignore synthesized keys that have a zero scan code.
        Key-up always runs in finally so Ctrl can never get stuck down.
        """
        def worker():
            try:
                import win32api
                import win32con
            except Exception:
                return
            try:
                user32 = ctypes.windll.user32

                def key(vk, up=False):
                    scan = int(user32.MapVirtualKeyW(int(vk), 0)) & 0xFF
                    flags = win32con.KEYEVENTF_KEYUP if up else 0
                    win32api.keybd_event(int(vk), scan, flags, 0)

                second = 0x2D if use_insert else 0x43  # VK_INSERT / 'C'
                key(win32con.VK_CONTROL)
                time.sleep(0.012)
                key(second)
                time.sleep(0.04)
            except Exception:
                second = 0x2D if use_insert else 0x43
            finally:
                try:
                    import win32api
                    import win32con

                    user32 = ctypes.windll.user32

                    def key_up(vk):
                        scan = int(user32.MapVirtualKeyW(int(vk), 0)) & 0xFF
                        win32api.keybd_event(int(vk), scan, win32con.KEYEVENTF_KEYUP, 0)

                    key_up(second)
                    key_up(win32con.VK_CONTROL)
                except Exception:
                    pass

        threading.Thread(target=worker, name="argos-copy-selection", daemon=True).start()

    def _poll_clipboard_for_popup(self, attempt, token):
        if token != getattr(self, "_popup_trigger_token", 0):
            return
        pos = self._pending_trigger_pos
        if pos is None:
            return
        try:
            seq_now = ctypes.windll.user32.GetClipboardSequenceNumber()
        except Exception:
            seq_now = self._clip_seq_before + 1
        if seq_now != self._clip_seq_before:
            self._pending_trigger_pos = None
            text = self._read_clipboard_text()
            self._show_popup_with_text(text, pos[0], pos[1])
            return
        if attempt >= 6:
            if getattr(self, "_clip_copy_round", 0) == 0:
                # Retry once with Ctrl+Insert; many editors/browsers honor it
                # even when Ctrl+C is intercepted by the focused control.
                self._clip_copy_round = 1
                self._send_copy_keys_async(use_insert=True)
                QTimer.singleShot(150, lambda: self._poll_clipboard_for_popup(0, token))
                return
            # Nothing was copied: either no text was selected (the user may
            # have copied a word earlier and just long-pressed the side key),
            # or the focused control refuses synthesized copy.  Use existing
            # clipboard as the copied-word path.
            self._pending_trigger_pos = None
            self._show_popup_from_clipboard(pos[0], pos[1])
            return
        QTimer.singleShot(100, lambda: self._poll_clipboard_for_popup(attempt + 1, token))

    def _show_popup_with_text(self, text, x, y):
        text = (text or "").strip()
        self._last_popup_query = text
        self.popup.show_for_text(text, x, y)

    def _show_popup_from_clipboard(self, x, y):
        text = self._read_clipboard_text() or ""
        text = text.strip()
        if len(text) > 1200:
            text = text[:1200]
        # Copying the newly selected text failed (or there was no selection).
        # If the clipboard still equals the previous popup query, showing it
        # again would look like the old word is stuck; show the no-selection
        # state instead of repeating a stale query.
        if text and self._last_popup_query and text.lower() == self._last_popup_query.lower():
            text = ""
        self._show_popup_with_text(text, x, y)

    # ------------------------------------------------------------------
    # Header actions
    # ------------------------------------------------------------------
    def about_action_triggered(self):
        _show_chinese_box(
            self,
            "关于",
            "Argos 翻译\n\n"
            "基于 Argos Translate 的本地离线神经机器翻译工具。\n"
            "支持中文、英语、日语、韩语等语言互译；\n"
            "语言包管理可下载或安装新的离线语言包。\n\n"
            "提示：词典释义来自在线词典，需要联网；翻译本身完全离线。",
            QMessageBox.Information,
        )

    def show_settings(self):
        if self._settings_window is None:
            self._settings_window = SettingsWindow(self)
        self._settings_window.show()
        self._settings_window.raise_()
        self._settings_window.activateWindow()

    def manage_packages_action_triggered(self):
        if self.packages_window is None:
            self.packages_window = ManagePackagesWindow()
            self.packages_window.packages_changed.connect(self.load_languages)
        self.packages_window.show()
        self.packages_window.raise_()
        self.packages_window.activateWindow()
        try:
            self.packages_window.reload_installed()
        except Exception:
            pass

    def changeEvent(self, event):
        super().changeEvent(event)
        if event.type() == QEvent.ActivationChange and self.isActiveWindow() and hasattr(self, "history_layout"):
            if self._prune_history_today(save=False):
                self.save_history()
                self.refresh_history()
                self.update_bottom_page(self.left_textEdit.toPlainText())

    def _setup_tray_icon(self):
        if not QSystemTrayIcon.isSystemTrayAvailable():
            return
        tray = QSystemTrayIcon(self)
        tray.setIcon(self.windowIcon())
        tray.setToolTip("Argos 翻译 · 划词翻译运行中")
        menu = QMenu(self)
        show_action = menu.addAction("显示主界面")
        show_action.triggered.connect(self.show_main_window)
        quit_action = menu.addAction("退出程序")
        quit_action.triggered.connect(self.quit_application)
        tray.setContextMenu(menu)
        tray.activated.connect(self._on_tray_activated)
        tray.show()
        self._tray_icon = tray

    def _on_tray_activated(self, reason):
        if reason in (QSystemTrayIcon.Trigger, QSystemTrayIcon.DoubleClick):
            self.show_main_window()

    def show_main_window(self):
        if self.isMinimized():
            self.showNormal()
        else:
            self.show()
        self.raise_()
        self.activateWindow()

    def quit_application(self):
        self._force_quit = True
        try:
            if self._tray_icon is not None:
                self._tray_icon.hide()
        except Exception:
            pass
        self.close()
        QApplication.quit()

    def closeEvent(self, event):
        # Clicking the close button hides to the system tray instead of
        # quitting, so the Raw Input mouse hook and selection translation
        # keep working in the background.
        if not getattr(self, "_force_quit", False) and self._tray_icon is not None:
            event.ignore()
            try:
                self.popup.close()
            except Exception:
                pass
            self.hide()
            if not self._tray_message_shown:
                self._tray_message_shown = True
                self._tray_icon.showMessage(
                    "Argos 翻译",
                    "已最小化到托盘，划词翻译仍在运行。\n点击托盘图标可重新打开，右键可退出程序。",
                    QSystemTrayIcon.Information,
                    3500,
                )
            return
        try:
            if self._tray_icon is not None:
                self._tray_icon.hide()
        except Exception:
            pass
        try:
            self.popup.close()
        except Exception:
            pass
        hook = getattr(self, "mouse_hook", None)
        if hook is not None:
            try:
                hook.stop()
            except Exception:
                pass
        worker = getattr(self, "worker_thread", None)
        if worker is not None:
            try:
                if worker.isRunning():
                    worker.wait(3000)
            except Exception:
                pass
        self.queued_translation = None
        super().closeEvent(event)


class GUIApplication:
    def __init__(self):
        # Give the process its own taskbar identity so Windows shows the orange
        # "译" icon instead of inheriting pythonw.exe's icon.
        try:
            ctypes.windll.shell32.SetCurrentProcessExplicitAppUserModelID(
                "ArgosTranslate.GUI.Desktop"
            )
        except Exception:
            pass
        self.app = QApplication([])
        # Hiding the main window to the tray must not end the event loop.
        self.app.setQuitOnLastWindowClosed(False)
        self.app.setStyle("Fusion")
        self.app.setFont(QFont("Microsoft YaHei UI", 11))
        self.app.setStyleSheet(APP_STYLESHEET)

        # Icon (set on the application before any window is created)
        icon_path = Path(os.path.dirname(__file__)) / "img" / "icon.png"
        if icon_path.exists():
            self.app.setWindowIcon(QIcon(str(icon_path)))

        self.main_window = GUIWindow()
        # Fallback in case the platform ignored the application-level icon.
        if icon_path.exists():
            self.main_window.setWindowIcon(QIcon(str(icon_path)))
            self.main_window.popup.setWindowIcon(QIcon(str(icon_path)))
        self.main_window.speech.start()

        # Global mouse hook for long-press forward side button
        self.mouse_hook = GlobalMouseHook(hold_seconds=0.5)
        self.mouse_hook.long_pressed.connect(self.main_window.handle_mouse_long_press)
        self.mouse_hook.start()
        self.main_window.mouse_hook = self.mouse_hook

        # Center window
        screen = self.app.primaryScreen()
        if screen is not None:
            geo = screen.availableGeometry()
            frame = self.main_window.frameGeometry()
            frame.moveCenter(geo.center())
            self.main_window.move(frame.topLeft())

        self.app.aboutToQuit.connect(self._cleanup)
        self.main_window.show()
        self.app.exec_()

    def _cleanup(self):
        try:
            self.mouse_hook.stop()
        except Exception:
            pass
        try:
            self.main_window.speech.stop()
        except Exception:
            pass


def main():
    app = GUIApplication()