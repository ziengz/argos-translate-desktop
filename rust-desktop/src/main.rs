#![windows_subsystem = "windows"]

mod ui;

use std::collections::HashMap;
use std::env;
use std::ffi::c_void;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use chrono::Local;
use serde::{Deserialize, Serialize};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    BOOL, COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM, HANDLE, HGLOBAL,
    ERROR_ALREADY_EXISTS, GetLastError,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreateSolidBrush,
    DEFAULT_CHARSET, DEFAULT_PITCH, DeleteDC, DeleteObject, EndPaint, GetDC, ReleaseDC, FillRect,
    GetTextExtentPoint32W, InvalidateRect, SetBkColor, SetBkMode, SetTextColor, SetWindowRgn,
    UpdateWindow, SelectObject, HBRUSH, HDC, HFONT, HBITMAP, HGDIOBJ, CLIP_DEFAULT_PRECIS,
    CLEARTYPE_QUALITY, FF_SWISS, OUT_DEFAULT_PRECIS, PAINTSTRUCT, OPAQUE, TRANSPARENT,
    GetDeviceCaps, LOGPIXELSX, DrawTextW, DRAW_TEXT_FORMAT, ClientToScreen,
};
use windows::Win32::Graphics::GdiPlus::{
    GdiplusStartup, GdiplusStartupInput, GdipCreateFromHDC, GdipDeleteGraphics,
    GdipSetSmoothingMode, GdipCreatePath, GdipDeletePath, GdipAddPathArc, GdipAddPathLine,
    GdipClosePathFigure, GdipFillPath, GdipDrawPath, GdipCreateSolidFill, GdipCreatePen1,
    GdipFillEllipse, GdipFillRectangle, GdipDrawLine, GdipDrawArc, GdipFillPolygon2,
    GdipDeleteBrush, GdipDeletePen, FillModeAlternate, SmoothingModeAntiAlias, UnitPixel,
    GpGraphics, GpPath, GpSolidFill, GpPen, GpBrush,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber, OpenClipboard,
    SetClipboardData,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{AttachThreadInput, CreateMutexW, GetCurrentThreadId};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OPENFILENAMEW, OFN_ALLOWMULTISELECT, OFN_EXPLORER, OFN_FILEMUSTEXIST,
    OFN_PATHMUSTEXIST,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetFocus, MapVirtualKeyW, ReleaseCapture, SetActiveWindow, SetCapture, SetFocus, keybd_event, KEYBD_EVENT_FLAGS,
    KEYEVENTF_KEYUP, MAP_VIRTUAL_KEY_TYPE, TrackMouseEvent, TRACKMOUSEEVENT, TME_LEAVE,
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    MOD_SHIFT, MOD_WIN,
};
use windows::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, RAWINPUTDEVICE, RAWINPUTDEVICE_FLAGS, RIDEV_INPUTSINK,
    RID_INPUT,
};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_DELETE,
    NIM_MODIFY, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DestroyMenu, DestroyWindow, DispatchMessageW, FindWindowW, GetClientRect, GetCursorPos, GetMessageW,
    GetSystemMetrics, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId,
    HICON, IsWindowVisible,
    KillTimer, LoadCursorW, LoadImageW, MessageBoxW, MoveWindow, PostMessageW, PostQuitMessage,
    BringWindowToTop, GetForegroundWindow, SwitchToThisWindow,
    RegisterClassW, RegisterWindowMessageW, SendMessageW, SetForegroundWindow, SetTimer,
    SetWindowPos, SetWindowTextW, ShowWindow, SystemParametersInfoW, TranslateMessage,
    TrackPopupMenu, SPI_GETWORKAREA, CS_DBLCLKS, CS_HREDRAW, CS_VREDRAW, EN_CHANGE,
    HWND_NOTOPMOST, HWND_TOP, HWND_TOPMOST, IDC_ARROW, IMAGE_ICON, LR_LOADFROMFILE, MB_ICONINFORMATION,
    MB_ICONWARNING, MB_OK, MB_YESNO, IDYES, MF_STRING, MSG, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_SHOWWINDOW, SW_HIDE, SW_MINIMIZE, SW_RESTORE, SW_SHOW, SW_SHOWNORMAL, SW_SHOWNOACTIVATE,
    WS_EX_NOACTIVATE,
    TPM_RETURNCMD, TPM_RIGHTBUTTON, WA_ACTIVE, WA_INACTIVE, WM_ACTIVATE, WM_APP, WM_CLOSE,
    WM_COMMAND, WM_CONTEXTMENU, WM_CREATE, WM_CTLCOLOREDIT, WM_CTLCOLORSTATIC, WM_DESTROY,
    WM_ERASEBKGND, WM_GETMINMAXINFO, WM_GETTEXT, WM_INPUT, WM_KILLFOCUS, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCLBUTTONDOWN, WM_PAINT, WM_RBUTTONUP,
    WM_SETFOCUS, WM_HOTKEY, WM_KEYDOWN, WM_SYSKEYDOWN,
    WM_SETICON, WM_SETTEXT, WM_SIZE, WM_TIMER, WNDCLASSW, WS_CAPTION, WS_CHILD, WS_EX_APPWINDOW,
    WS_EX_TOOLWINDOW, WS_MINIMIZEBOX, WS_OVERLAPPED, WS_OVERLAPPEDWINDOW, WS_POPUP, WS_SYSMENU,
    WS_VISIBLE, ICON_BIG, ICON_SMALL, MINMAXINFO, SWP_NOZORDER, WS_CLIPCHILDREN, SYSTEM_METRICS_INDEX, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    SetProcessDPIAware, WINDOW_STYLE, WINDOW_EX_STYLE,
    CallWindowProcW, SetWindowLongPtrW, GWLP_WNDPROC, WNDPROC,
};

const DT_CENTER_ALIGN: u32 = 0x00000001;
const DT_LEFT: u32 = 0x0000;
const DT_RIGHT: u32 = 0x0002;
const DT_VCENTER: u32 = 0x0004;
const DT_WORDBREAK: u32 = 0x0010;
const DT_SINGLELINE: u32 = 0x0020;
const DT_END_ELLIPSIS: u32 = 0x8000;
const DT_NOPREFIX: u32 = 0x0800;
const EM_SETLIMITTEXT: u32 = 0x00C5;
const EM_SETMARGINS: u32 = 0x00D3;
const EM_SETRECT: u32 = 0x00B3;
const EM_GETRECT: u32 = 0x00B2;
const EM_LINESCROLL: u32 = 0x00B6;
const EM_GETLINECOUNT: u32 = 0x00BA;
const EM_LINEINDEX: u32 = 0x00BB;
const EM_GETFIRSTVISIBLELINE: u32 = 0x00CE;
const EM_POSFROMCHAR: u32 = 0x00D6;
const EC_LEFTMARGIN: u32 = 0x0001;
const EC_RIGHTMARGIN: u32 = 0x0002;
// Global show-selection-translation shortcut (registered with RegisterHotKey).
// Default: Alt + X — left thumb on Alt, ring finger on the adjacent X key.
const HOTKEY_ID: i32 = 0x4201;
const DEFAULT_HOTKEY_MODS: u32 = 0x0001; // MOD_ALT
const DEFAULT_HOTKEY_VK: u32 = 0x58;     // 'X'
const CF_UNICODETEXT: u32 = 13;
const RIDEV_INPUTSINK_CONST: u32 = RIDEV_INPUTSINK.0;
const CREATE_NO_WINDOW: u32 = 0x08000000;
const WM_TRANS_RESULT: u32 = WM_APP + 1;
const WM_DICT_RESULT: u32 = WM_APP + 2;
const WM_POLL_CAPTURE: u32 = WM_APP + 3;
const WM_PKG_RESULT: u32 = WM_APP + 5;
const WM_INDEX_RESULT: u32 = WM_APP + 6;
const WM_SHOW_MAIN: u32 = WM_APP + 7;
const WM_TRAY: u32 = WM_APP + 10;
const TIMER_DEBOUNCE: usize = 1;
const TIMER_POLL: usize = 3;
const TIMER_DICT: usize = 4;
const TIMER_COPY: usize = 5;
const TIMER_HISTORY: usize = 6;
const TIMER_TTS: usize = 7;
const TTS_MAIN_SOURCE: u8 = 1;
const TTS_MAIN_OUTPUT: u8 = 2;
const TTS_POPUP_SOURCE: u8 = 3;
const TTS_POPUP_TARGET: u8 = 4;
const WM_LBUTTONDBLCLK_C: u32 = 0x0203;
const WM_RBUTTONDOWN_C: u32 = 0x0204;
const WM_RBUTTONUP_C: u32 = 0x0205;
const WM_MOUSELEAVE_C: u32 = 0x02A3;
const WM_SETCURSOR_C: u32 = 0x0020;
const IDC_SRC: i32 = 1001;
const IDC_OUT: i32 = 1002;
const IDC_DL_SEARCH: i32 = 1003;
const IDC_LANG_SEARCH: i32 = 1004;
const TRAY_SHOW: usize = 101;
const TRAY_QUIT: usize = 102;
const ES_MULTILINE: u32 = 0x0004;
const ES_AUTOVSCROLL: u32 = 0x0040;
const ES_READONLY: u32 = 0x0800;
const ES_NOHIDESEL: u32 = 0x0100;
const ES_WANTRETURN: u32 = 0x1000;
const WM_NCLBUTTONDOWN_CONST: u32 = 0x00A1;
const HTCAPTION_CONST: usize = 2;

const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}
pub const C_BG: COLORREF = rgb(0xF6, 0xF0, 0xE7);
pub const C_CARD: COLORREF = rgb(0xFF, 0xFC, 0xF8);
pub const C_ACCENT: COLORREF = rgb(0xD2, 0x64, 0x3C);
pub const C_ACCENT_DARK: COLORREF = rgb(0xB5, 0x4E, 0x2A);
pub const C_ACCENT_SOFT: COLORREF = rgb(0xF8, 0xE2, 0xD5);
pub const C_TEXT: COLORREF = rgb(0x3D, 0x31, 0x28);
pub const C_MUTED: COLORREF = rgb(0x8C, 0x7A, 0x6B);
pub const C_BORDER: COLORREF = rgb(0xEF, 0xE5, 0xD8);
pub const C_BORDER_STRONG: COLORREF = rgb(0xE3, 0xD5, 0xC4);
pub const C_SOFT: COLORREF = rgb(0xF5, 0xEF, 0xE6);
pub const C_SOFT_HOVER: COLORREF = rgb(0xEF, 0xE3, 0xD4);
pub const C_CHIP: COLORREF = rgb(0xF4, 0xEB, 0xDD);
pub const C_CHIP_BORDER: COLORREF = rgb(0xEA, 0xDC, 0xC9);
pub const C_TABLE_HEAD: COLORREF = rgb(0xF4, 0xEB, 0xDD);
pub const C_DANGER_BG: COLORREF = rgb(0xFB, 0xEC, 0xE7);
pub const C_DANGER_BORDER: COLORREF = rgb(0xF1, 0xD3, 0xC7);
pub const C_DICT_BOX: COLORREF = rgb(0xFB, 0xF6, 0xEE);
pub const C_GREEN: COLORREF = rgb(0x4F, 0x8A, 0x5B);
pub const C_WHITE: COLORREF = rgb(0xFF, 0xFF, 0xFF);
pub const C_COUNTER: COLORREF = rgb(0xB3, 0xA3, 0x92);
pub const C_BTN_TEXT: COLORREF = rgb(0x5B, 0x4A, 0x3D);
pub const C_TITLE: COLORREF = rgb(0x4A, 0x3D, 0x33);
pub const C_PLACEHOLDER: COLORREF = rgb(0x9B, 0x8B, 0x7B);

pub fn argb(c: COLORREF) -> u32 {
    let v = c.0;
    let r = v & 0xFF;
    let g = (v >> 8) & 0xFF;
    let b = (v >> 16) & 0xFF;
    0xFF00_0000 | (r << 16) | (g << 8) | b
}

static APP_PTR: AtomicPtr<AppState> = AtomicPtr::new(null_mut());

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
fn ptr_from_wide(v: &[u16]) -> PCWSTR {
    PCWSTR(v.as_ptr())
}
fn loword(v: usize) -> u32 {
    (v & 0xFFFF) as u32
}
fn hiword(v: isize) -> u32 {
    ((v >> 16) & 0xFFFF) as u32
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct HistoryEntry {
    #[serde(default)]
    input: String,
    #[serde(default)]
    output: String,
    #[serde(rename = "from", default)]
    from: String,
    #[serde(default)]
    to: String,
    #[serde(default)]
    from_code: String,
    #[serde(default)]
    to_code: String,
    #[serde(default)]
    time: String,
}

#[derive(Clone, Default)]
pub struct EditHistory {
    pub undo: Vec<String>,
    pub redo: Vec<String>,
    pub last: String,
}

#[derive(Clone, Default, Debug)]
pub struct DictEntry {
    pub word: String,
    pub pos: String,
    pub meaning: String,
}

#[derive(Clone, Default, Debug)]
pub struct DictResult {
    pub query: String,
    pub kind: String,
    pub headword: String,
    pub phonetic_us: String,
    pub phonetic_uk: String,
    pub entries: Vec<DictEntry>,
    pub error: bool,
}

#[derive(Clone, PartialEq)]
pub enum Action {
    Minimize,
    CloseToTray,
    ManagePackages,
    Settings,
    About,
    LangSource,
    LangTarget,
    SwapLang,
    SpeakSource,
    ClearInput,
    SpeakOutput,
    CopyOutput,
    History(usize),
    ClearHistory,
    DictWord(String),
    PopupPin,
    PopupClose,
    PopupSpeakSource,
    PopupSpeakTarget,
    PopupCopy,
    PopupEntry(String),
    LangSelect { source: bool, code: String },
    SettingsDone,
    ToggleAutostart,
    HotkeyCapture,
    HotkeyReset,
    ManageDownload,
    ManageInstallLocal,
    ManageUninstall(usize),
    ManageReadme(usize),
    DownloadRefresh,
    DownloadRetry,
    DownloadReadme(usize),
    DownloadInstall(usize),
}

struct TransReq {
    id: u64,
    text: String,
    from: String,
    to: String,
}
struct TransResult {
    id: u64,
    ok: bool,
    text: String,
    error: String,
    req_text: String,
    from: String,
    to: String,
}
#[derive(Clone, Copy, PartialEq)]
enum DictTarget {
    Main,
    Popup,
}
struct DictReq {
    query: String,
    target: DictTarget,
}
struct DictRes {
    query: String,
    target: DictTarget,
    result: DictResult,
}
struct TtsReq {
    text: String,
    lang: String,
    target: u8,
}
struct CaptureResult {
    seq_changed: bool,
    text: String,
}
struct PkgResult {
    ok: bool,
    error: String,
}
struct IndexResult {
    ok: bool,
    error: String,
    packages: Vec<PackageInfo>,
}

#[derive(Default)]
pub struct PopupState {
    pub visible: bool,
    pub pinned: bool,
    pub user_moved: bool,
    pub query: String,
    pub translation: String,
    pub loading: bool,
    pub error: String,
    pub dict: Option<DictResult>,
    pub rect: RECT,
    pub anchor: (i32, i32),
    pub from: String,
    pub to: String,
    pub height: i32,
}

#[derive(Clone, Default)]
pub struct PackageInfo {
    pub from_code: String,
    pub to_code: String,
    pub from_name: String,
    pub to_name: String,
    pub version: String,
    pub argos_type: String,
    pub links: Vec<String>,
    pub raw: String,
    pub readme: String,
    pub dir: Option<PathBuf>,
    pub size_mb: f64,
}

pub struct Fonts {
    pub logo30: HFONT,
    pub page25: HFONT,
    pub card17: HFONT,
    pub body20: HFONT,
    pub body16: HFONT,
    pub body15: HFONT,
    pub body15s: HFONT,
    pub body14: HFONT,
    pub body14s: HFONT,
    pub body14b: HFONT,
    pub body13: HFONT,
    pub dict30: HFONT,
    pub popup24: HFONT,
    pub popup21: HFONT,
    pub entry17b: HFONT,
}

pub struct Brushes {
    pub bg: HBRUSH,
    pub card: HBRUSH,
    pub soft: HBRUSH,
}

pub struct AppState {
    pub hwnd: HWND,
    pub hwnd_src: HWND,
    pub hwnd_out: HWND,
    pub hwnd_popup: HWND,
    pub hwnd_lang: HWND,
    pub hwnd_lang_search: HWND,
    pub hwnd_settings: HWND,
    pub hwnd_manage: HWND,
    pub hwnd_download: HWND,
    pub hwnd_dl_search: HWND,
    pub scale: f32,
    pub fonts: Fonts,
    pub brushes: Brushes,
    pub icon: HICON,
    pub gp_token: usize,
    // Languages
    pub languages: Vec<(String, String)>,
    pub auto_detect: bool,
    pub source_lang: String,
    pub target_lang: String,
    pub manual_target: bool,
    pub last_detected: Option<String>,
    // Text
    pub source_text: String,
    pub output_text: String,
    pub translating: bool,
    pub main_req_id: u64,
    pub popup_req_id: u64,
    pub copy_main_reset: bool,
    pub copy_popup_reset: bool,
    pub tts_loading: Option<u8>,
    pub tts_spin: i32,
    // Output box hover scrollbar (overlay, only while content overflows)
    pub out_hover: bool,
    pub out_scroll_track: RECT,
    pub out_scroll_thumb: RECT,
    pub out_scroll_max_first: i32,
    pub out_scroll_visible: i32,
    pub out_scroll_dragging: bool,
    pub out_scroll_drag_off: i32,
    // Dictionary
    pub dict_query: String,
    pub dict_loading: bool,
    pub dict_result: Option<DictResult>,
    pub dict_scroll: i32,
    pub dict_content_h: i32,
    // History
    pub history: Vec<HistoryEntry>,
    pub pending_history: Option<(String, String, String, String)>,
    pub live_history: Option<(String, String, String)>,
    pub edit_hist: [EditHistory; 3],
    pub undo_applying: bool,
    pub hist_scroll: i32,
    pub hist_content_h: i32,
    pub hist_view_h: i32,
    pub dict_view_h: i32,
    // Hits
    pub main_hits: Vec<(RECT, Action)>,
    pub hover: Option<Action>,
    pub main_src_pill_rc: RECT,
    pub main_tgt_pill_rc: RECT,
    pub popup_hits: Vec<(RECT, Action)>,
    pub popup_hover: Option<Action>,
    pub popup: PopupState,
    pub popup_dragging: bool,
    pub popup_drag_dx: i32,
    pub popup_drag_dy: i32,
    pub main_dragging: bool,
    pub main_drag_dx: i32,
    pub main_drag_dy: i32,
    pub last_popup_query: String,
    pub lang_hits: Vec<(RECT, Action)>,
    pub lang_hover: Option<Action>,
    pub lang_is_source: bool,
    pub lang_query: String,
    pub lang_scroll: i32,
    pub lang_content_h: i32,
    pub lang_updating: bool,
    pub lang_closed_at: Option<Instant>,
    pub lang_closed_source: bool,
    pub settings_hits: Vec<(RECT, Action)>,
    pub settings_hover: Option<Action>,
    pub autostart: bool,
    // Selection-translation hotkey (configurable in Settings)
    pub hotkey_mods: u32,
    pub hotkey_vk: u32,
    pub hotkey_registered: bool,
    pub hotkey_capturing: bool,
    pub hotkey_error: String,
    pub manage_hits: Vec<(RECT, Action)>,
    pub manage_hover: Option<Action>,
    pub manage_scroll: i32,
    pub manage_content_h: i32,
    pub manage_view_h: i32,
    pub download_hits: Vec<(RECT, Action)>,
    pub download_hover: Option<Action>,
    pub download_scroll: i32,
    pub download_content_h: i32,
    pub download_view_h: i32,
    pub installed: Vec<PackageInfo>,
    pub available: Vec<PackageInfo>,
    pub dl_loaded: bool,
    pub dl_loading: bool,
    pub dl_error: String,
    pub dl_query: String,
    pub installing: Option<(String, String)>,
    // Channels
    pub translate_tx: Sender<TransReq>,
    pub trans_rx: Receiver<TransResult>,
    pub dict_tx: Sender<DictReq>,
    pub dict_rx: Receiver<DictRes>,
    pub tts_tx: Sender<TtsReq>,
    pub tts_done_rx: Receiver<u8>,
    pub pkg_rx: Receiver<PkgResult>,
    pub idx_rx: Receiver<IndexResult>,
    pub pkg_tx2: Sender<PkgResult>,
    pub idx_tx2: Sender<IndexResult>,
    // Input/misc
    pub tray_added: bool,
    pub taskbar_created_msg: u32,
    pub capture: Arc<Mutex<Option<CaptureResult>>>,
    pub capture_pos: (i32, i32),
    pub src_orig: isize,
    pub out_orig: isize,
    pub lang_search_orig: isize,
    pub dl_search_orig: isize,
}

#[derive(Serialize, Deserialize, Clone)]
struct AppConfig {
    hotkey_mods: u32,
    hotkey_vk: u32,
}

fn vk_to_name(vk: u32) -> String {
    match vk {
        0x30..=0x39 => ((vk as u8) as char).to_string(),
        0x41..=0x5A => ((vk as u8) as char).to_string(),
        0x70..=0x87 => format!("F{}", vk - 0x70 + 1),
        0x20 => "空格".into(),
        0x0D => "回车".into(),
        0x09 => "Tab".into(),
        0x1B => "Esc".into(),
        0x08 => "退格".into(),
        0x2E => "Delete".into(),
        0x2D => "Insert".into(),
        0x24 => "Home".into(),
        0x23 => "End".into(),
        0x21 => "PageUp".into(),
        0x22 => "PageDown".into(),
        0x25 => "←".into(),
        0x26 => "↑".into(),
        0x27 => "→".into(),
        0x28 => "↓".into(),
        0xBA => ";".into(),
        0xBB => "=".into(),
        0xBC => ",".into(),
        0xBD => "-".into(),
        0xBE => ".".into(),
        0xBF => "/".into(),
        0xC0 => "`".into(),
        0xDB => "[".into(),
        0xDC => "\\".into(),
        0xDD => "]".into(),
        0xDE => "'".into(),
        _ => format!("VK_{:02X}", vk),
    }
}

fn format_hotkey(mods: u32, vk: u32) -> String {
    let mut parts: Vec<String> = Vec::new();
    if mods & MOD_CONTROL.0 != 0 { parts.push("Ctrl".into()); }
    if mods & MOD_ALT.0 != 0 { parts.push("Alt".into()); }
    if mods & MOD_SHIFT.0 != 0 { parts.push("Shift".into()); }
    if mods & MOD_WIN.0 != 0 { parts.push("Win".into()); }
    parts.push(vk_to_name(vk));
    parts.join(" + ")
}

fn is_modifier_vk(vk: u32) -> bool {
    matches!(vk, 0x10 | 0x11 | 0x12 | 0x5B | 0x5C | 0xA0..=0xA5)
}

fn validate_hotkey(mods: u32, vk: u32) -> Result<(), &'static str> {
    if vk == 0 || is_modifier_vk(vk) {
        return Err("请按下包含主按键的组合键");
    }
    // Requiring Ctrl or Alt keeps the shortcut out of ordinary typing and
    // leaves Shift-only / Win-only OS shortcuts untouched.
    if mods & (MOD_CONTROL.0 | MOD_ALT.0) == 0 {
        return Err("快捷键需包含 Ctrl 或 Alt");
    }
    if mods == MOD_ALT.0 {
        // Common Windows / menu / browser shortcuts.
        if matches!(vk, 0x73 | 0x09 | 0x1B | 0x20 | 0x25 | 0x26 | 0x27 | 0x28 | 0x46 | 0x45 | 0x56 | 0x48 | 0x44) {
            return Err("该组合为常用快捷键，请换一个");
        }
    }
    if mods == MOD_CONTROL.0 && (0x41..=0x5A).contains(&vk) {
        return Err("Ctrl + 字母多为常用快捷键，请改用 Alt + 按键");
    }
    if (mods == MOD_CONTROL.0 || mods == (MOD_CONTROL.0 | MOD_SHIFT.0)) && vk == 0x1B {
        return Err("该组合被系统占用");
    }
    Ok(())
}

fn config_path() -> Option<PathBuf> {
    env::var("USERPROFILE").ok().map(|p| PathBuf::from(p).join(".argos-translate").join("gui_config.json"))
}

unsafe fn app<'a>() -> &'a mut AppState {
    &mut *APP_PTR.load(Ordering::Relaxed)
}

// ---------------------------------------------------------------------------
// Backend helpers
// ---------------------------------------------------------------------------
pub fn exe_dir() -> PathBuf {
    env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|q| q.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn find_python() -> Option<PathBuf> {
    if let Ok(p) = env::var("ARGOS_PYTHON") {
        let pb = PathBuf::from(p);
        if pb.is_file() {
            return Some(pb);
        }
    }
    let ed = exe_dir();
    let mut candidates = vec![
        ed.join("python").join("python.exe"),
        ed.join("env").join("Scripts").join("python.exe"),
        PathBuf::from(r"E:\argos-translate-master\env\Scripts\python.exe"),
        PathBuf::from(r"E:\python\python.exe"),
    ];
    if let Some(p) = ed.parent() {
        candidates.push(
            p.join("argos-translate-master")
                .join("env")
                .join("Scripts")
                .join("python.exe"),
        );
    }
    candidates.into_iter().find(|c| c.is_file())
}

fn find_backend(name: &str) -> Option<PathBuf> {
    let ed = exe_dir();
    let mut candidates = vec![ed.join("backend").join(name)];
    if let Some(p) = ed.parent() {
        candidates.push(
            p.join("argos-translate-master")
                .join("rust-desktop")
                .join("backend")
                .join(name),
        );
    }
    candidates.push(PathBuf::from(r"E:\argos-translate-master\rust-desktop\backend").join(name));
    candidates.into_iter().find(|c| c.is_file())
}

fn start_python(script: &str, args: &[String]) -> Option<Child> {
    let py = find_python()?;
    let sc = find_backend(script)?;
    let ed = exe_dir();
    let mut cmd = Command::new(py);
    cmd.arg(sc);
    for a in args {
        cmd.arg(a);
    }
    cmd.current_dir(&ed)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUNBUFFERED", "1")
        .env("PYTHONUTF8", "1")
        .creation_flags(CREATE_NO_WINDOW);
    // Prefer bundled resources next to the executable so the release package
    // works without the original source checkout.
    let voices = ed.join("models").join("piper_voices");
    if voices.is_dir() {
        cmd.env("ARGOS_PIPER_VOICES", &voices);
    }
    let portable_packages = ed.join("packages");
    if portable_packages.is_dir() {
        cmd.env("ARGOS_PACKAGES_DIR", &portable_packages);
    }
    cmd.spawn().ok()
}

struct PyProc {
    child: Child,
    out: BufReader<ChildStdout>,
}
impl PyProc {
    fn spawn(script: &str) -> Option<PyProc> {
        let mut child = start_python(script, &[])?;
        let stdout = child.stdout.take()?;
        Some(PyProc {
            child,
            out: BufReader::new(stdout),
        })
    }
    fn kill(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn post_msg(hwnd: HWND, msg: u32) {
    unsafe {
        let _ = PostMessageW(hwnd, msg, WPARAM(0), LPARAM(0));
    }
}

fn spawn_translate_worker(hwnd: HWND, rx: Receiver<TransReq>, res_tx: Sender<TransResult>) {
    let hwnd_val = hwnd.0 as isize;
    thread::spawn(move || {
        let target_hwnd = HWND(hwnd_val as *mut c_void);
        let mut proc: Option<PyProc> = None;
        loop {
            let mut req = if proc.is_some() {
                match rx.recv_timeout(Duration::from_secs(40)) {
                    Ok(r) => r,
                    Err(RecvTimeoutError::Timeout) => {
                        if let Some(mut p) = proc.take() {
                            p.kill();
                        }
                        continue;
                    }
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            } else {
                match rx.recv() {
                    Ok(r) => r,
                    Err(_) => break,
                }
            };
            // Collapse queued requests: only the newest text matters.
            while let Ok(newer) = rx.try_recv() {
                req = newer;
            }
            if proc.is_none() {
                match PyProc::spawn("argos_worker.py") {
                    Some(p) => proc = Some(p),
                    None => {
                        let _ = res_tx.send(TransResult {
                            id: req.id,
                            ok: false,
                            text: String::new(),
                            error: "找不到可用的 Argos Python 后端".into(),
                            req_text: req.text,
                            from: req.from,
                            to: req.to,
                        });
                        post_msg(target_hwnd, WM_TRANS_RESULT);
                        continue;
                    }
                }
            }
            let p = proc.as_mut().unwrap();
            let line = serde_json::json!({
                "id": req.id, "text": req.text, "from": req.from, "to": req.to
            })
            .to_string();
            let mut wrote = true;
            if let Some(stdin) = p.child.stdin.as_mut() {
                if writeln!(stdin, "{}", line).is_err() || stdin.flush().is_err() {
                    wrote = false;
                }
            } else {
                wrote = false;
            }
            if !wrote {
                p.kill();
                proc = None;
                let _ = res_tx.send(TransResult {
                    id: req.id,
                    ok: false,
                    text: String::new(),
                    error: "翻译后端写入失败".into(),
                    req_text: req.text,
                    from: req.from,
                    to: req.to,
                });
                post_msg(target_hwnd, WM_TRANS_RESULT);
                continue;
            }
            let mut resp = String::new();
            let read_res = p.out.read_line(&mut resp);
            if read_res.is_err() || resp.trim().is_empty() {
                p.kill();
                proc = None;
                let _ = res_tx.send(TransResult {
                    id: req.id,
                    ok: false,
                    text: String::new(),
                    error: "翻译后端已退出".into(),
                    req_text: req.text,
                    from: req.from,
                    to: req.to,
                });
                post_msg(target_hwnd, WM_TRANS_RESULT);
                continue;
            }
            let val: serde_json::Value = serde_json::from_str(resp.trim()).unwrap_or_default();
            let ok_flag = val.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
            let text = val.get("text").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let err = val.get("error").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let _ = res_tx.send(TransResult {
                id: req.id,
                ok: ok_flag,
                text,
                error: err,
                req_text: req.text,
                from: req.from,
                to: req.to,
            });
            post_msg(target_hwnd, WM_TRANS_RESULT);
        }
        if let Some(mut p) = proc {
            p.kill();
        }
    });
}

#[link(name = "winmm")]
extern "system" {
    fn PlaySoundW(psz_sound: *const u16, hmod: isize, fdw_sound: u32) -> i32;
}

fn tts_cache_path() -> PathBuf {
    if let Ok(profile) = env::var("USERPROFILE") {
        let dir = PathBuf::from(profile).join(".argos-translate").join("tts");
        let _ = fs::create_dir_all(&dir);
        return dir.join(format!("speech_rust_{}.wav", std::process::id()));
    }
    env::temp_dir().join("argos_rust_tts.wav")
}

fn spawn_tts_worker(done_tx: Sender<u8>) -> Sender<TtsReq> {
    let (tx, rx) = mpsc::channel::<TtsReq>();
    thread::spawn(move || {
        while let Ok(req) = rx.recv() {
            let out = tts_cache_path();
            let args = vec![req.text.clone(), req.lang.clone(), out.to_string_lossy().to_string()];
            let child = start_python("tts_worker.py", &args);
            let mut ok = false;
            if let Some(mut c) = child {
                if let Ok(st) = c.wait() {
                    ok = st.success();
                }
            }
            if ok && out.is_file() {
                let w = wide(&out.to_string_lossy());
                unsafe {
                    let _ = PlaySoundW(std::ptr::null(), 0, 0x40);
                    let _ = PlaySoundW(w.as_ptr(), 0, 0x0001 | 0x0002 | 0x00020000);
                }
            }
            let _ = done_tx.send(req.target);
        }
    });
    tx
}

// ---------------------------------------------------------------------------
// Dictionary
// ---------------------------------------------------------------------------
fn clean_text(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn truncate_meaning(s: &str, limit: usize) -> String {
    let s = clean_text(s);
    if s.chars().count() > limit {
        let mut out: String = s.chars().take(limit).collect();
        while out.ends_with([' ', '；', ';', '，', ',']) {
            out.pop();
        }
        out.push('…');
        out
    } else {
        s
    }
}
fn split_pos(text: &str) -> (String, String) {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() && i < 8 && bytes[i].is_ascii_alphabetic() {
        i += 1;
    }
    if i > 0 && i < bytes.len() && bytes[i] == b'.' {
        let mut j = i + 1;
        while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t') {
            j += 1;
        }
        return (text[..j].trim().to_string(), text[j..].trim().to_string());
    }
    (String::new(), text.to_string())
}

fn lookup_dictionary_http(query: &str) -> DictResult {
    let q = query.trim();
    let mut base = DictResult {
        query: q.to_string(),
        headword: q.to_string(),
        ..Default::default()
    };
    if q.is_empty() {
        return base;
    }
    let resp = ureq::get("https://dict.youdao.com/jsonapi")
        .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/120.0 Safari/537.36")
        .query("q", q)
        .timeout(Duration::from_secs(6))
        .call();
    let body = match resp {
        Ok(r) => r.into_string().unwrap_or_default(),
        Err(_) => {
            base.error = true;
            return base;
        }
    };
    let data: serde_json::Value = match serde_json::from_str(&body) {
        Ok(v) => v,
        Err(_) => {
            base.error = true;
            return base;
        }
    };
    if let Some(w) = data.get("ec").and_then(|e| e.get("word")).and_then(|w| w.as_array()).and_then(|a| a.first()) {
        let mut entries = Vec::new();
        if let Some(trs_arr) = w.get("trs").and_then(|v| v.as_array()) {
            for trs in trs_arr {
                if let Some(tr_arr) = trs.get("tr").and_then(|v| v.as_array()) {
                    for tr in tr_arr {
                        let Some(l) = tr.get("l") else { continue };
                        let text = match l.get("i") {
                            Some(serde_json::Value::String(s)) => s.clone(),
                            Some(serde_json::Value::Array(arr)) => {
                                let mut t = String::new();
                                for part in arr {
                                    if let Some(s) = part.as_str() {
                                        t.push_str(s);
                                    } else if let Some(s) = part.get("#text").and_then(|v| v.as_str()) {
                                        t.push_str(s);
                                    }
                                }
                                t
                            }
                            _ => String::new(),
                        };
                        let text = clean_text(&text);
                        if text.is_empty() { continue; }
                        let (pos, meaning) = split_pos(&text);
                        entries.push(DictEntry {
                            word: q.to_string(),
                            pos,
                            meaning: truncate_meaning(&meaning, 160),
                        });
                    }
                }
            }
        }
        if !entries.is_empty() {
            base.kind = "en".into();
            base.phonetic_us = w.get("usphone").and_then(|v| v.as_str()).unwrap_or("").to_string();
            base.phonetic_uk = w.get("ukphone").and_then(|v| v.as_str()).unwrap_or("").to_string();
            base.entries = entries;
            return base;
        }
    }
    if let Some(words) = data.get("ce").and_then(|e| e.get("word")).and_then(|w| w.as_array()) {
        let mut entries = Vec::new();
        for w in words {
            if let Some(trs_arr) = w.get("trs").and_then(|v| v.as_array()) {
                for trs in trs_arr {
                    if let Some(tr_arr) = trs.get("tr").and_then(|v| v.as_array()) {
                        for tr in tr_arr {
                            let Some(l) = tr.get("l") else { continue };
                            let pos = clean_text(l.get("pos").and_then(|v| v.as_str()).unwrap_or(""));
                            let mut word_text = String::new();
                            let mut meaning = clean_text(l.get("#tran").and_then(|v| v.as_str()).unwrap_or(""));
                            if let Some(val) = l.get("i") {
                                if let Some(arr) = val.as_array() {
                                    for part in arr {
                                        if word_text.is_empty() {
                                            if let Some(s) = part.get("#text").and_then(|v| v.as_str()) {
                                                word_text = clean_text(s);
                                            } else if let Some(s) = part.as_str() {
                                                if !s.trim().is_empty() {
                                                    word_text = clean_text(s);
                                                }
                                            }
                                        }
                                    }
                                    if meaning.is_empty() {
                                        let mut t = String::new();
                                        for part in arr {
                                            if let Some(s) = part.as_str() { t.push_str(s); }
                                        }
                                        meaning = clean_text(&t);
                                    }
                                } else if let Some(s) = val.as_str() {
                                    if word_text.is_empty() { word_text = clean_text(s); }
                                }
                            }
                            meaning = meaning.trim_end_matches(['；', ';', ' ']).to_string();
                            if word_text.is_empty() && meaning.is_empty() { continue; }
                            entries.push(DictEntry {
                                word: if word_text.is_empty() { q.to_string() } else { word_text },
                                pos,
                                meaning: truncate_meaning(&meaning, 160),
                            });
                        }
                    }
                }
            }
        }
        if !entries.is_empty() {
            base.kind = "zh".into();
            base.entries = entries;
            return base;
        }
    }
    base
}

fn spawn_dict_worker(rx: Receiver<DictReq>, res_tx: Sender<DictRes>, hwnd: HWND) {
    let hwnd_val = hwnd.0 as isize;
    thread::spawn(move || {
        let target_hwnd = HWND(hwnd_val as *mut c_void);
        let mut cache: HashMap<String, DictResult> = HashMap::new();
        while let Ok(req) = rx.recv() {
            let key = req.query.to_lowercase();
            let result = if let Some(r) = cache.get(&key) {
                r.clone()
            } else {
                let r = lookup_dictionary_http(&req.query);
                if !r.error {
                    if cache.len() > 300 { cache.clear(); }
                    cache.insert(key, r.clone());
                }
                r
            };
            let _ = res_tx.send(DictRes { query: req.query, target: req.target, result });
            post_msg(target_hwnd, WM_DICT_RESULT);
        }
    });
}

// ---------------------------------------------------------------------------
// Clipboard / Raw input helpers
// ---------------------------------------------------------------------------
unsafe fn clipboard_text_win32() -> String {
    for _ in 0..5 {
        if OpenClipboard(None).is_ok() {
            let result = (|| {
                let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
                let global = HGLOBAL(handle.0);
                let ptr = GlobalLock(global) as *const u16;
                if ptr.is_null() { return Some(String::new()); }
                let size = GlobalSize(global) / 2;
                let mut len = 0usize;
                while len < size && *ptr.add(len) != 0 { len += 1; }
                let slice = std::slice::from_raw_parts(ptr, len);
                let s = String::from_utf16_lossy(slice);
                let _ = GlobalUnlock(global);
                Some(s)
            })().unwrap_or_default();
            let _ = CloseClipboard();
            return result;
        }
        thread::sleep(Duration::from_millis(10));
    }
    String::new()
}

unsafe fn clipboard_set_text_win32(text: &str) {
    let data = wide(text);
    let bytes = data.len() * 2;
    for _ in 0..5 {
        if OpenClipboard(None).is_ok() {
            let _ = EmptyClipboard();
            if let Ok(h) = GlobalAlloc(GMEM_MOVEABLE, bytes) {
                let p = GlobalLock(h) as *mut u16;
                if !p.is_null() {
                    std::ptr::copy_nonoverlapping(data.as_ptr(), p, data.len());
                    let _ = GlobalUnlock(h);
                    let _ = SetClipboardData(CF_UNICODETEXT, HANDLE(h.0));
                }
            }
            let _ = CloseClipboard();
            return;
        }
        thread::sleep(Duration::from_millis(10));
    }
}

fn send_ctrl_c(use_insert: bool) {
    unsafe {
        let second: u8 = if use_insert { 0x2D } else { 0x43 };
        let scan = MapVirtualKeyW(second as u32, MAP_VIRTUAL_KEY_TYPE(0)) as u8;
        keybd_event(0x11, 0, KEYBD_EVENT_FLAGS(0), 0);
        thread::sleep(Duration::from_millis(12));
        keybd_event(second, scan, KEYBD_EVENT_FLAGS(0), 0);
        thread::sleep(Duration::from_millis(40));
        keybd_event(second, scan, KEYEVENTF_KEYUP, 0);
        keybd_event(0x11, 0, KEYEVENTF_KEYUP, 0);
    }
}

// ---------------------------------------------------------------------------
// Fonts / resources
// ---------------------------------------------------------------------------
fn make_font(px: i32, weight: i32, italic: bool, face: &str) -> HFONT {
    let face_w = wide(face);
    unsafe {
        CreateFontW(
            -px, 0, 0, 0, weight, if italic { 1 } else { 0 }, 0, 0, DEFAULT_CHARSET.0 as u32,
            OUT_DEFAULT_PRECIS.0 as u32, CLIP_DEFAULT_PRECIS.0 as u32, CLEARTYPE_QUALITY.0 as u32,
            (DEFAULT_PITCH.0 as u32) | (FF_SWISS.0 as u32), ptr_from_wide(&face_w),
        )
    }
}

fn load_app_icon() -> HICON {
    let mut dir = env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(env::temp_dir);
    dir.push("ArgosRust");
    let _ = fs::create_dir_all(&dir);
    let path = dir.join("icon.ico");
    let bytes: &[u8] = include_bytes!("../resources/icon.ico");
    let _ = fs::write(&path, bytes);
    let w = wide(&path.to_string_lossy());
    unsafe {
        LoadImageW(None, ptr_from_wide(&w), IMAGE_ICON, 0, 0, LR_LOADFROMFILE)
            .map(|h| HICON(h.0))
            .unwrap_or_else(|_| HICON(null_mut()))
    }
}

fn packages_dir() -> Option<PathBuf> {
    env::var("USERPROFILE").ok().map(|p| PathBuf::from(p).join(".local").join("share").join("argos-translate").join("packages"))
}
fn argos_data_dir() -> Option<PathBuf> {
    env::var("USERPROFILE").ok().map(|p| PathBuf::from(p).join(".local").join("share").join("argos-translate"))
}

fn work_area() -> RECT {
    let mut rc = RECT::default();
    unsafe {
        let ok = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut rc as *mut _ as *mut c_void), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)).is_ok();
        if !ok {
            rc = RECT { left: 0, top: 0, right: GetSystemMetrics(SYSTEM_METRICS_INDEX(0)), bottom: GetSystemMetrics(SYSTEM_METRICS_INDEX(1)) };
        }
    }
    rc
}

fn get_autostart() -> bool {
    for name in ["ArgosTranslateRust", "ArgosTranslateGUI"] {
        let output = Command::new("reg")
            .args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "/v", name])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        if let Ok(o) = output {
            if String::from_utf8_lossy(&o.stdout).contains(name) {
                return true;
            }
        }
    }
    false
}

fn set_autostart(on: bool) -> bool {
    if on {
        let exe = env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
        let quoted = format!("\"{}\"", exe);
        let st = Command::new("reg")
            .args(["add", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "/v", "ArgosTranslateRust", "/t", "REG_SZ", "/d", &quoted, "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
        let _ = Command::new("reg")
            .args(["delete", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "/v", "ArgosTranslateGUI", "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        matches!(st, Ok(s) if s.success())
    } else {
        for name in ["ArgosTranslateRust", "ArgosTranslateGUI"] {
            let _ = Command::new("reg")
                .args(["delete", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "/v", name, "/f"])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
        }
        true
    }
}

// ---------------------------------------------------------------------------
// Language tables
// ---------------------------------------------------------------------------
pub fn lang_display_code(code: &str, fallback_name: &str) -> String {
    let raw = code.trim();
    let norm = raw.replace('-', "_");
    let mapped = match norm.as_str() {
        "en" => Some("英语"), "zh" => Some("中文"), "zt" => Some("中文（繁体）"),
        "ja" => Some("日语"), "ko" => Some("韩语"), "fr" => Some("法语"), "de" => Some("德语"),
        "es" | "es_ES" => Some("西班牙语"), "ru" => Some("俄语"), "pt" => Some("葡萄牙语"),
        "pb" => Some("葡萄牙语（巴西）"), "pt_BR" => Some("巴西葡萄牙语"), "it" => Some("意大利语"),
        "ar" => Some("阿拉伯语"), "az" => Some("阿塞拜疆语"), "eu" => Some("巴斯克语"),
        "ca" => Some("加泰罗尼亚语"), "cs" => Some("捷克语"), "da" => Some("丹麦语"),
        "nl" => Some("荷兰语"), "eo" => Some("世界语"), "fi" => Some("芬兰语"),
        "gl" => Some("加利西亚语"), "el" => Some("希腊语"), "he" => Some("希伯来语"),
        "hi" => Some("印地语"), "hu" => Some("匈牙利语"), "id" => Some("印尼语"),
        "ga" => Some("爱尔兰语"), "ky" => Some("吉尔吉斯语"), "ms" => Some("马来语"),
        "fa" => Some("波斯语"), "pl" => Some("波兰语"), "ro" => Some("罗马尼亚语"),
        "sk" => Some("斯洛伐克语"), "sw" => Some("斯瓦希里语"), "sv" => Some("瑞典语"),
        "th" => Some("泰语"), "tr" => Some("土耳其语"), "uk" => Some("乌克兰语"),
        "ur" => Some("乌尔都语"), "vi" => Some("越南语"), "nb" | "no" => Some("挪威语"),
        "sq" => Some("阿尔巴尼亚语"), "bn" => Some("孟加拉语"), "bg" => Some("保加利亚语"),
        "et" => Some("爱沙尼亚语"), "lv" => Some("拉脱维亚语"), "lt" => Some("立陶宛语"),
        "sl" => Some("斯洛文尼亚语"), "tl" => Some("他加禄语"),
        _ => None,
    };
    if let Some(m) = mapped { return m.to_string(); }
    let low = norm.to_lowercase();
    let by_name = match low.as_str() {
        "albanian" => Some("阿尔巴尼亚语"), "arabic" => Some("阿拉伯语"),
        "azerbaijani" => Some("阿塞拜疆语"), "basque" => Some("巴斯克语"),
        "bengali" => Some("孟加拉语"), "bulgarian" => Some("保加利亚语"),
        "catalan" => Some("加泰罗尼亚语"), "chinese" => Some("中文"),
        "chinese (traditional)" => Some("中文（繁体）"), "czech" => Some("捷克语"),
        "danish" => Some("丹麦语"), "dutch" => Some("荷兰语"), "english" => Some("英语"),
        "esperanto" => Some("世界语"), "estonian" => Some("爱沙尼亚语"), "finnish" => Some("芬兰语"),
        "french" => Some("法语"), "galician" => Some("加利西亚语"), "german" => Some("德语"),
        "greek" => Some("希腊语"), "hebrew" => Some("希伯来语"), "hindi" => Some("印地语"),
        "hungarian" => Some("匈牙利语"), "indonesian" => Some("印尼语"), "irish" => Some("爱尔兰语"),
        "italian" => Some("意大利语"), "japanese" => Some("日语"), "korean" => Some("韩语"),
        "kyrgyz" => Some("吉尔吉斯语"), "latvian" => Some("拉脱维亚语"),
        "lithuanian" => Some("立陶宛语"), "malay" => Some("马来语"), "norwegian" => Some("挪威语"),
        "persian" => Some("波斯语"), "polish" => Some("波兰语"), "portuguese" => Some("葡萄牙语"),
        "portuguese (brazil)" => Some("葡萄牙语（巴西）"), "romanian" => Some("罗马尼亚语"),
        "russian" => Some("俄语"), "slovak" => Some("斯洛伐克语"), "slovenian" => Some("斯洛文尼亚语"),
        "spanish" => Some("西班牙语"), "swahili" => Some("斯瓦希里语"), "swedish" => Some("瑞典语"),
        "tagalog" => Some("他加禄语"), "thai" => Some("泰语"), "turkish" => Some("土耳其语"),
        "ukrainian" => Some("乌克兰语"), "urdu" => Some("乌尔都语"), "vietnamese" => Some("越南语"),
        _ => None,
    };
    let _ = by_name;
    if let Some((base, _)) = norm.split_once('_') {
        if base != norm {
            let b = lang_display_code(base, "");
            if b != "未知语言" { return b; }
        }
    }
    let n = fallback_name.trim();
    if !n.is_empty() {
        if n.to_lowercase() != norm.to_lowercase() {
            return n.to_string();
        }
    }
    "未知语言".to_string()
}

pub fn lang_initial(name: &str) -> &'static str {
    match name {
        "中文" | "中文（繁体）" => "Z", "英语" => "Y", "日语" => "R", "韩语" => "H",
        "法语" => "F", "德语" => "D", "西班牙语" => "X", "俄语" => "E",
        "葡萄牙语" | "葡萄牙语（巴西）" => "P", "巴西葡萄牙语" => "B", "意大利语" => "Y",
        "阿拉伯语" => "A", "泰语" => "T", "越南语" => "Y", "印尼语" => "Y",
        "荷兰语" => "H", "波兰语" => "B", "土耳其语" => "T", "瑞典语" => "R",
        "希伯来语" | "希腊语" | "匈牙利语" => "X", "捷克语" | "加泰罗尼亚语" | "加利西亚语" | "吉尔吉斯语" => "J",
        "芬兰语" => "F", "丹麦语" => "D", "挪威语" => "N", "乌克兰语" => "W",
        "罗马尼亚语" => "L", "马来语" | "孟加拉语" => "M", "印地语" => "Y",
        "巴斯克语" | "波兰语" | "波斯语" | "保加利亚语" => "B", "斯洛伐克语" | "斯瓦希里语" | "世界语" | "斯洛文尼亚语" => "S",
        "阿塞拜疆语" | "爱尔兰语" | "阿尔巴尼亚语" | "爱沙尼亚语" => "A",
        "乌尔都语" => "W", "拉脱维亚语" | "立陶宛语" => "L", "他加禄语" => "T",
        _ => "Z",
    }
}

pub fn detect_language_code(text: &str) -> Option<&'static str> {
    let (mut han, mut kana, mut hangul, mut cyrillic, mut arabic, mut hebrew, mut thai, mut devanagari, mut greek, mut latin) =
        (0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
    for ch in text.chars() {
        let o = ch as u32;
        if (0x3040..=0x30FF).contains(&o) { kana += 1; }
        else if (0x4E00..=0x9FFF).contains(&o) || (0x3400..=0x4DBF).contains(&o) { han += 1; }
        else if (0xAC00..=0xD7AF).contains(&o) || (0x1100..=0x11FF).contains(&o) || (0x3130..=0x318F).contains(&o) { hangul += 1; }
        else if (0x0400..=0x04FF).contains(&o) { cyrillic += 1; }
        else if (0x0600..=0x06FF).contains(&o) { arabic += 1; }
        else if (0x0590..=0x05FF).contains(&o) { hebrew += 1; }
        else if (0x0E00..=0x0E7F).contains(&o) { thai += 1; }
        else if (0x0900..=0x097F).contains(&o) { devanagari += 1; }
        else if (0x0370..=0x03FF).contains(&o) { greek += 1; }
        else if ch.is_alphabetic() { latin += 1; }
    }
    if kana > 0 { return Some("ja"); }
    if hangul > 0 { return Some("ko"); }
    if han > 0 { return Some("zh"); }
    if cyrillic > 0 { return Some("ru"); }
    if arabic > 0 { return Some("ar"); }
    if hebrew > 0 { return Some("he"); }
    if thai > 0 { return Some("th"); }
    if devanagari > 0 { return Some("hi"); }
    if greek > 0 { return Some("el"); }
    if latin > 0 { return Some("en"); }
    None
}

// ---------------------------------------------------------------------------
// Package / index helpers
// ---------------------------------------------------------------------------
pub fn parse_available_value(v: &serde_json::Value) -> Option<PackageInfo> {
    let obj = v.as_object()?;
    let pkg_type = obj.get("type").and_then(|x| x.as_str()).unwrap_or("translate").to_string();
    if pkg_type == "sbd" { return None; }
    let from_code = obj.get("from_code").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let to_code = obj.get("to_code").and_then(|x| x.as_str()).unwrap_or("").to_string();
    if from_code.is_empty() || to_code.is_empty() { return None; }
    let from_name = obj.get("from_name").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let to_name = obj.get("to_name").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let version = obj.get("package_version").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let links: Vec<String> = obj.get("links").and_then(|x| x.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default();
    let code = obj.get("code").and_then(|x| x.as_str()).map(|s| s.to_string())
        .unwrap_or_else(|| format!("{}-{}_{}", pkg_type, from_code, to_code));
    let mut raw_obj = obj.clone();
    raw_obj.insert("code".into(), serde_json::Value::String(code));
    raw_obj.entry("type").or_insert_with(|| serde_json::Value::String(pkg_type.clone()));
    let raw = serde_json::Value::Object(raw_obj).to_string();
    Some(PackageInfo {
        from_code, to_code, from_name, to_name, version,
        argos_type: pkg_type, links, raw, ..Default::default()
    })
}

pub fn parse_available_index(text: &str) -> Option<Vec<PackageInfo>> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let arr = v.as_array()?;
    let mut out: Vec<PackageInfo> = arr.iter().filter_map(parse_available_value).collect();
    out.sort_by(|a, b| {
        (a.from_code.clone(), a.to_code.clone(), a.version.clone())
            .cmp(&(b.from_code.clone(), b.to_code.clone(), b.version.clone()))
    });
    Some(out)
}

impl AppState {
    pub fn s(&self, v: i32) -> i32 {
        (v as f32 * self.scale).round() as i32
    }
    pub fn f(&self, v: f32) -> f32 {
        v * self.scale
    }
    pub fn lang_name(&self, code: &str) -> String {
        lang_display_code(code, "")
    }
    pub fn pair_installed(&self, from: &str, to: &str) -> bool {
        self.installed.iter().any(|p| p.from_code == from && p.to_code == to)
    }
    pub fn reload_installed(&mut self) {
        let mut out = Vec::new();
        if let Some(dir) = packages_dir() {
            if let Ok(rd) = fs::read_dir(dir) {
                let mut entries: Vec<_> = rd.flatten().collect();
                entries.sort_by_key(|e| e.file_name());
                for ent in entries {
                    let p = ent.path();
                    if !p.is_dir() { continue; }
                    let meta_text = fs::read_to_string(p.join("metadata.json")).ok();
                    let Some(meta_text) = meta_text else { continue; };
                    let Ok(m) = serde_json::from_str::<serde_json::Value>(&meta_text) else { continue; };
                    let fc = m.get("from_code").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let tc = m.get("to_code").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    if fc.is_empty() || tc.is_empty() { continue; }
                    if out.iter().any(|x: &PackageInfo| x.from_code == fc && x.to_code == tc) {
                        continue;
                    }
                    let mut size = 0u64;
                    fn dir_size(p: &Path) -> u64 {
                        let mut total = 0;
                        if let Ok(rd) = fs::read_dir(p) {
                            for e in rd.flatten() {
                                let ep = e.path();
                                if ep.is_dir() { total += dir_size(&ep); }
                                else if let Ok(m) = e.metadata() { total += m.len(); }
                            }
                        }
                        total
                    }
                    size += dir_size(&p);
                    let readme = fs::read_to_string(p.join("README.md")).unwrap_or_default();
                    out.push(PackageInfo {
                        from_code: fc,
                        to_code: tc,
                        from_name: m.get("from_name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                        to_name: m.get("to_name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                        version: m.get("package_version").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                        argos_type: m.get("type").and_then(|v| v.as_str()).unwrap_or("translate").to_string(),
                        readme,
                        dir: Some(p),
                        size_mb: size as f64 / 1024.0 / 1024.0,
                        ..Default::default()
                    });
                }
            }
        }
        self.installed = out;
    }
    pub fn reload_languages(&mut self) {
        self.reload_installed();
        let mut codes: Vec<String> = Vec::new();
        for p in &self.installed {
            for c in [&p.from_code, &p.to_code] {
                if !c.is_empty() && !codes.iter().any(|x| x == c) {
                    if lang_display_code(c, "") != "未知语言" {
                        codes.push(c.clone());
                    }
                }
            }
        }
        let order = ["zh", "en", "ja", "ko", "fr", "de", "es", "ru", "it", "pt", "ar", "tr", "nl", "pl", "vi", "th", "id", "uk", "cs", "sv", "el", "he", "hi", "ro", "hu", "fi", "da", "no", "nb", "sk", "bg", "ca", "gl", "eu", "fa", "ur", "ms", "sw", "az", "ky", "ga", "eo", "sq", "bn", "et", "lv", "lt", "sl", "tl"];
        let mut ordered: Vec<String> = Vec::new();
        for o in order {
            if codes.iter().any(|x| x == o) { ordered.push(o.to_string()); }
        }
        for c in &codes {
            if !ordered.contains(c) { ordered.push(c.clone()); }
        }
        self.languages = ordered.into_iter().map(|c| {
            let name = lang_display_code(&c, "");
            (c, name)
        }).collect();
        if !self.lang_installed(&self.source_lang) {
            self.source_lang = if self.lang_installed("zh") { "zh".into() } else if self.lang_installed("en") { "en".into() } else { self.languages.first().map(|x| x.0.clone()).unwrap_or_default() };
        }
        if !self.lang_installed(&self.target_lang) || self.target_lang == self.source_lang {
            let wanted = if self.source_lang == "en" { "zh" } else { "en" }.to_string();
            if self.lang_installed(&wanted) && wanted != self.source_lang {
                self.target_lang = wanted;
            } else {
                self.target_lang = self.languages.iter().map(|x| x.0.clone()).find(|c| *c != self.source_lang).unwrap_or_default();
            }
        }
        if self.auto_detect {
            self.last_detected = None;
            let txt = self.source_text.clone();
            self.apply_auto_languages(&txt);
        }
    }
    pub fn lang_installed(&self, code: &str) -> bool {
        self.languages.iter().any(|(c, _)| c == code)
    }
    pub fn default_target_for_source(&self, src: &str) -> String {
        let base = src.split('_').next().unwrap_or(src);
        let wanted = if matches!(base, "zh" | "zt" | "ja" | "ko") { "en" } else { "zh" };
        if wanted != src && self.lang_installed(wanted) {
            return wanted.to_string();
        }
        self.languages.iter().map(|x| x.0.clone()).find(|c| c != src).unwrap_or_else(|| "en".into())
    }
    pub fn apply_auto_languages(&mut self, text: &str) -> bool {
        let Some(code) = detect_language_code(text) else { return false; };
        if !self.lang_installed(code) { return false; }
        let changed = self.last_detected.as_deref() != Some(code);
        self.source_lang = code.to_string();
        if changed || !self.manual_target {
            let tgt = self.default_target_for_source(code);
            if self.lang_installed(&tgt) { self.target_lang = tgt; }
        }
        if changed {
            self.last_detected = Some(code.to_string());
            self.manual_target = false;
        }
        true
    }
    pub fn resolve_languages_for_text(&self, text: &str) -> Option<(String, String)> {
        let det = detect_language_code(text).unwrap_or("en");
        let mut src = det.to_string();
        if !self.lang_installed(&src) {
            src = if self.lang_installed("en") { "en".into() } else { self.languages.first()?.0.clone() };
        }
        let mut tgt = if matches!(src.split('_').next().unwrap_or(""), "zh" | "zt") { "en".to_string() } else { "zh".to_string() };
        if !self.lang_installed(&tgt) || tgt == src {
            tgt = self.languages.iter().map(|x| x.0.clone()).find(|c| *c != src)?;
        }
        Some((src, tgt))
    }

    // History
    fn history_path() -> Option<PathBuf> {
        env::var("USERPROFILE").ok().map(|p| PathBuf::from(p).join(".argos-translate").join("gui_history.json"))
    }
    fn today_prefix() -> String {
        Local::now().format("%Y-%m-%d").to_string()
    }
    fn prune_history_today(&mut self) -> bool {
        let before = self.history.len();
        let prefix = Self::today_prefix();
        self.history.retain(|h| h.time.starts_with(&prefix) && !h.input.trim().is_empty());
        self.history.len() != before
    }
    fn load_history(&mut self) {
        let mut hist: Vec<HistoryEntry> = Vec::new();
        if let Some(p) = Self::history_path() {
            if let Ok(data) = fs::read_to_string(&p) {
                if let Ok(v) = serde_json::from_str::<Vec<HistoryEntry>>(&data) { hist = v; }
            }
        }
        self.history = hist;
        let changed = self.prune_history_today();
        if changed { self.save_history(); }
    }
    fn save_history(&self) {
        if let Some(p) = Self::history_path() {
            if let Some(parent) = p.parent() { let _ = fs::create_dir_all(parent); }
            if let Ok(s) = serde_json::to_string_pretty(&self.history) { let _ = fs::write(p, s); }
        }
    }

    // Config / selection-translation hotkey
    fn load_config(&mut self) {
        if let Some(p) = config_path() {
            if let Ok(data) = fs::read_to_string(&p) {
                if let Ok(c) = serde_json::from_str::<AppConfig>(&data) {
                    if validate_hotkey(c.hotkey_mods, c.hotkey_vk).is_ok() {
                        self.hotkey_mods = c.hotkey_mods;
                        self.hotkey_vk = c.hotkey_vk;
                    }
                }
            }
        }
    }
    fn save_config(&self) {
        if let Some(p) = config_path() {
            if let Some(parent) = p.parent() { let _ = fs::create_dir_all(parent); }
            let c = AppConfig { hotkey_mods: self.hotkey_mods, hotkey_vk: self.hotkey_vk };
            if let Ok(s) = serde_json::to_string_pretty(&c) { let _ = fs::write(p, s); }
        }
    }
    pub fn hotkey_label(&self) -> String {
        format_hotkey(self.hotkey_mods, self.hotkey_vk)
    }
    unsafe fn invalidate_settings(&self) {
        if !self.hwnd_settings.0.is_null() {
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_settings, None, false);
        }
    }
    unsafe fn unregister_hotkey(&mut self) {
        if self.hotkey_registered && !self.hwnd.0.is_null() {
            let _ = UnregisterHotKey(self.hwnd, HOTKEY_ID);
        }
        self.hotkey_registered = false;
    }
    unsafe fn register_hotkey_candidate(&mut self, mods: u32, vk: u32) -> bool {
        if self.hwnd.0.is_null() { return false; }
        self.unregister_hotkey();
        let fs = HOT_KEY_MODIFIERS(mods | MOD_NOREPEAT.0);
        let ok = RegisterHotKey(self.hwnd, HOTKEY_ID, fs, vk).is_ok();
        self.hotkey_registered = ok;
        ok
    }
    pub unsafe fn register_hotkey(&mut self) -> bool {
        let mods = self.hotkey_mods;
        let vk = self.hotkey_vk;
        self.register_hotkey_candidate(mods, vk)
    }
    pub unsafe fn start_hotkey_capture(&mut self) {
        self.unregister_hotkey();
        self.hotkey_capturing = true;
        self.hotkey_error.clear();
        let _ = SetForegroundWindow(self.hwnd_settings);
        let _ = SetFocus(self.hwnd_settings);
        self.invalidate_settings();
    }
    pub unsafe fn cancel_hotkey_capture(&mut self) {
        if !self.hotkey_capturing { return; }
        self.hotkey_capturing = false;
        self.hotkey_error.clear();
        if !self.register_hotkey() {
            self.hotkey_error = "原快捷键注册失败，可能已被其他程序占用".into();
        }
        self.invalidate_settings();
    }
    pub unsafe fn apply_captured_hotkey(&mut self, vk: u32, mods: u32) {
        if is_modifier_vk(vk) { return; }
        let mods = mods & (MOD_CONTROL.0 | MOD_ALT.0 | MOD_SHIFT.0 | MOD_WIN.0);
        if let Err(msg) = validate_hotkey(mods, vk) {
            self.hotkey_error = msg.to_string();
            self.invalidate_settings();
            return;
        }
        if self.register_hotkey_candidate(mods, vk) {
            self.hotkey_mods = mods;
            self.hotkey_vk = vk;
            self.hotkey_capturing = false;
            self.hotkey_error.clear();
            self.save_config();
        } else {
            self.hotkey_error = "该快捷键已被其他程序占用，请换一个".into();
        }
        self.invalidate_settings();
    }
    pub unsafe fn reset_hotkey_default(&mut self) {
        self.hotkey_capturing = false;
        let old_mods = self.hotkey_mods;
        let old_vk = self.hotkey_vk;
        if self.register_hotkey_candidate(DEFAULT_HOTKEY_MODS, DEFAULT_HOTKEY_VK) {
            self.hotkey_mods = DEFAULT_HOTKEY_MODS;
            self.hotkey_vk = DEFAULT_HOTKEY_VK;
            self.hotkey_error.clear();
            self.save_config();
        } else {
            if old_mods != DEFAULT_HOTKEY_MODS || old_vk != DEFAULT_HOTKEY_VK {
                let _ = self.register_hotkey_candidate(old_mods, old_vk);
            }
            self.hotkey_error = "默认快捷键注册失败，可能已被其他程序占用".into();
        }
        self.invalidate_settings();
    }
    pub fn add_history(&mut self, input: &str, output: &str, from: &str, to: &str) {
        let input = input.trim();
        if input.is_empty() { return; }
        self.prune_history_today();
        let entry = HistoryEntry {
            input: input.to_string(),
            output: output.trim().to_string(),
            from: self.lang_name(from),
            to: self.lang_name(to),
            from_code: from.to_string(),
            to_code: to.to_string(),
            time: Local::now().format("%Y-%m-%d %H:%M").to_string(),
        };
        self.history.retain(|h| !(h.input == entry.input && h.from_code == entry.from_code && h.to_code == entry.to_code));
        self.history.insert(0, entry);
        self.history.truncate(100);
        self.save_history();
    }

    // Child edit helpers
    pub fn get_source_text(&self) -> String {
        unsafe {
            let len = GetWindowTextLengthW(self.hwnd_src) as usize;
            let mut buf = vec![0u16; len + 1];
            GetWindowTextW(self.hwnd_src, &mut buf);
            let end = buf.iter().position(|&x| x == 0).unwrap_or(len);
            String::from_utf16_lossy(&buf[..end]).replace("\r\n", "\n")
        }
    }
    fn get_edit_text(h: HWND) -> String {
        unsafe {
            let len = GetWindowTextLengthW(h) as usize;
            let mut buf = vec![0u16; len + 1];
            GetWindowTextW(h, &mut buf);
            let end = buf.iter().position(|&x| x == 0).unwrap_or(len);
            String::from_utf16_lossy(&buf[..end])
        }
    }
    fn set_edit_text(h: HWND, text: &str) {
        unsafe {
            let w = wide(text);
            let _ = SetWindowTextW(h, ptr_from_wide(&w));
        }
    }
    pub fn track_edit_text(&mut self, which: usize, cur: String) {
        if self.undo_applying || which > 2 { return; }
        let eh = &mut self.edit_hist[which];
        if eh.last == cur { return; }
        let prev = std::mem::replace(&mut eh.last, cur);
        eh.undo.push(prev);
        if eh.undo.len() > 200 { eh.undo.remove(0); }
        eh.redo.clear();
    }
    pub unsafe fn apply_edit_undo_redo(&mut self, which: usize, redo: bool) {
        if which > 2 { return; }
        let target = {
            let eh = &mut self.edit_hist[which];
            if redo {
                if let Some(next) = eh.redo.pop() {
                    let cur = std::mem::replace(&mut eh.last, next.clone());
                    eh.undo.push(cur);
                    Some(next)
                } else { None }
            } else if let Some(prev) = eh.undo.pop() {
                let cur = std::mem::replace(&mut eh.last, prev.clone());
                eh.redo.push(cur);
                Some(prev)
            } else { None }
        };
        let Some(text) = target else { return; };
        let h = match which { 0 => self.hwnd_src, 1 => self.hwnd_lang_search, _ => self.hwnd_dl_search };
        if h.0.is_null() { return; }
        self.undo_applying = true;
        Self::set_edit_text(h, &text);
        // Move caret to the end of restored text.
        SendMessageW(h, 0x00B1, WPARAM(usize::MAX), LPARAM(-1));
        match which {
            0 => self.on_source_changed(),
            1 => self.on_lang_query_changed(),
            _ => self.on_dl_query_changed(),
        }
        self.undo_applying = false;
        let _ = InvalidateRect(h, None, true);
    }
    pub fn set_source_text(&mut self, text: &str) {
        if self.source_text == text && self.get_source_text() == text { return; }
        // Programmatic replacement (history click, dictionary word, clear):
        // do not treat it as live typing history.
        self.pending_history = None;
        self.live_history = None;
        unsafe { let _ = KillTimer(self.hwnd, TIMER_HISTORY); }
        Self::set_edit_text(self.hwnd_src, text);
        self.source_text = text.to_string();
        self.track_edit_text(0, self.get_source_text());
        self.on_source_changed();
    }
    fn set_output_text(&mut self, text: &str) {
        self.output_text = text.to_string();
        Self::set_edit_text(self.hwnd_out, text);
        unsafe {
            let _ = InvalidateRect(self.hwnd_out, None, true);
            if !self.hwnd.0.is_null() {
                let _ = InvalidateRect(self.hwnd, None, false);
            }
        }
    }

    // ---- Output box hover scrollbar -------------------------------------
    // The output EDIT stays read-only and unfocusable. Its vertical scroll is
    // driven by wheel / the thin overlay bar painted inside the card gutter to
    // the right of the control, so text never overlaps the indicator.
    pub unsafe fn output_scroll_metrics(&self) -> (i32, i32, i32) {
        if self.hwnd_out.0.is_null() { return (0, 0, 0); }
        let total = SendMessageW(self.hwnd_out, EM_GETLINECOUNT, WPARAM(0), LPARAM(0)).0 as i32;
        if total <= 1 { return (total, 1, 0); }
        let ci0 = SendMessageW(self.hwnd_out, EM_LINEINDEX, WPARAM(0), LPARAM(0)).0 as isize;
        let ci1 = SendMessageW(self.hwnd_out, EM_LINEINDEX, WPARAM(1), LPARAM(0)).0 as isize;
        let y0 = ((SendMessageW(self.hwnd_out, EM_POSFROMCHAR, WPARAM(ci0 as usize), LPARAM(0)).0 >> 16) & 0xFFFF) as i32;
        let y1 = ((SendMessageW(self.hwnd_out, EM_POSFROMCHAR, WPARAM(ci1 as usize), LPARAM(0)).0 >> 16) & 0xFFFF) as i32;
        let mut pitch = y1 - y0;
        if pitch <= 0 { pitch = self.s(30); }
        let mut fmt = RECT::default();
        SendMessageW(self.hwnd_out, EM_GETRECT, WPARAM(0), LPARAM(&mut fmt as *mut RECT as isize));
        let view_h = (fmt.bottom - fmt.top).max(pitch);
        let visible = (view_h / pitch).max(1).min(total);
        let first = SendMessageW(self.hwnd_out, EM_GETFIRSTVISIBLELINE, WPARAM(0), LPARAM(0)).0 as i32;
        let first = first.max(0).min((total - visible).max(0));
        (total, visible, first)
    }

    pub unsafe fn scroll_output_to(&mut self, target: i32) -> bool {
        if self.hwnd_out.0.is_null() { return false; }
        let (total, visible, first) = self.output_scroll_metrics();
        let max_first = (total - visible).max(0);
        let target = target.clamp(0, max_first);
        if target == first { return false; }
        SendMessageW(self.hwnd_out, EM_LINESCROLL, WPARAM(0), LPARAM((target - first) as isize));
        if !self.hwnd.0.is_null() {
            let _ = InvalidateRect(self.hwnd, None, false);
        }
        true
    }

    pub unsafe fn scroll_output_by(&mut self, lines: i32) -> bool {
        if self.hwnd_out.0.is_null() { return false; }
        let (total, visible, first) = self.output_scroll_metrics();
        let max_first = (total - visible).max(0);
        let target = (first + lines).clamp(0, max_first);
        self.scroll_output_to(target)
    }

    pub unsafe fn scroll_output_wheel(&mut self, delta: i32) {
        if delta == 0 { return; }
        let notches = delta as f32 / 120.0;
        let mut lines = -(notches * 3.0).round() as i32;
        if lines == 0 { lines = if delta > 0 { -1 } else { 1 }; }
        let _ = self.scroll_output_by(lines);
    }

    pub unsafe fn cursor_in_output_zone(&self, screen_pt: POINT) -> bool {
        if self.hwnd_out.0.is_null() { return false; }
        let mut r = RECT::default();
        if GetWindowRect(self.hwnd_out, &mut r).is_err() { return false; }
        screen_pt.x >= r.left
            && screen_pt.x <= r.right + self.s(18)
            && screen_pt.y >= r.top - self.s(2)
            && screen_pt.y <= r.bottom + self.s(2)
    }

    pub unsafe fn update_out_hover(&mut self, on: bool) {
        if self.out_hover != on {
            self.out_hover = on;
            if !self.hwnd.0.is_null() {
                let _ = InvalidateRect(self.hwnd, None, false);
            }
        }
    }

    // Input / translation flow
    pub fn on_source_changed(&mut self) {
        let mut text = self.get_source_text();
        let prev_text = self.source_text.clone();
        if text.chars().count() > 5000 {
            text = text.chars().take(5000).collect();
            Self::set_edit_text(self.hwnd_src, &text);
        }
        self.source_text = text.clone();
        if text != prev_text {
            self.pending_history = None;
            unsafe { let _ = KillTimer(self.hwnd, TIMER_HISTORY); }
            if let Some((live_input, live_from, live_to)) = self.live_history.clone() {
                let prev = live_input.trim();
                let cur = text.trim();
                if !cur.is_empty() && cur != prev && (cur.starts_with(prev) || prev.starts_with(cur)) {
                    // Still typing the same sentence: drop the provisional
                    // history chip so only the finished text is remembered.
                    if let Some(pos) = self.history.iter().position(|h| h.input == live_input && h.from_code == live_from && h.to_code == live_to) {
                        self.history.remove(pos);
                        self.hist_scroll = 0;
                        self.save_history();
                    }
                    self.live_history = None;
                } else if cur != prev {
                    self.live_history = None;
                }
            }
        }
        unsafe { let _ = InvalidateRect(self.hwnd_src, None, true); }
        if self.auto_detect && !text.trim().is_empty() {
            self.apply_auto_languages(&text);
        }
        if text.trim().is_empty() {
            self.dict_result = None;
            self.dict_loading = false;
            self.dict_query.clear();
            self.dict_scroll = 0;
            self.translating = false;
            if !self.output_text.is_empty() {
                self.set_output_text("");
            }
            self.hist_scroll = 0;
            unsafe { let _ = KillTimer(self.hwnd, TIMER_DICT); }
        } else {
            self.dict_loading = true;
            self.dict_result = None;
            self.dict_scroll = 0;
            let q = text.trim().to_string();
            self.dict_query = q;
            unsafe {
                let _ = KillTimer(self.hwnd, TIMER_DICT);
                let _ = SetTimer(self.hwnd, TIMER_DICT, 550, None);
            }
        }
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_DEBOUNCE);
            let _ = SetTimer(self.hwnd, TIMER_DEBOUNCE, 450, None);
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd, None, false);
        }
    }

    pub fn clear_input(&mut self) {
        self.set_source_text("");
    }

    pub fn translate_now(&mut self) {
        unsafe { let _ = KillTimer(self.hwnd, TIMER_DEBOUNCE); }
        let text = self.get_source_text();
        self.source_text = text.clone();
        if text.trim().is_empty() {
            self.translating = false;
            if !self.output_text.is_empty() { self.set_output_text(""); }
            return;
        }
        if self.source_lang.is_empty() || self.target_lang.is_empty() { return; }
        let from = self.source_lang.clone();
        let to = self.target_lang.clone();
        if !self.pair_installed(&from, &to) {
            self.translating = false;
            let msg = "未安装该语言对的语言包，请点击右上角「语言包管理」安装。".to_string();
            self.set_output_text(&msg);
            unsafe { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd, None, false); }
            return;
        }
        self.request_translation(text, from, to, false);
    }

    pub fn trigger_pending(&mut self) {
        self.translate_now();
    }

    fn request_translation(&mut self, text: String, from: String, to: String, popup: bool) {
        self.main_req_id += 1;
        let id = self.main_req_id;
        if popup {
            self.popup.loading = true;
            self.popup.translation.clear();
            self.popup.error.clear();
            self.popup_req_id = id;
            self.popup.from = from.clone();
            self.popup.to = to.clone();
            unsafe { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_popup, None, false); }
        } else {
            self.translating = true;
            self.set_output_text("翻译中…");
            unsafe { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd, None, false); }
        }
        let _ = self.translate_tx.send(TransReq { id, text, from, to });
    }

    fn request_dictionary(&mut self, query: String, target: DictTarget) {
        let q = query.trim().to_string();
        if q.is_empty() { return; }
        if target == DictTarget::Main {
            self.dict_query = q.clone();
            self.dict_loading = true;
            self.dict_result = None;
        }
        let _ = self.dict_tx.send(DictReq { query: q, target });
    }

    fn lookup_main_dictionary(&mut self) {
        let q = self.get_source_text().trim().to_string();
        if q.is_empty() { return; }
        self.dict_query = q.clone();
        self.dict_loading = true;
        self.dict_result = None;
        self.dict_scroll = 0;
        let _ = self.dict_tx.send(DictReq { query: q, target: DictTarget::Main });
    }

    fn on_trans_result(&mut self) {
        while let Ok(res) = self.trans_rx.try_recv() {
            if res.id == self.popup_req_id && self.popup.visible && res.req_text == self.popup.query {
                self.popup.loading = false;
                if res.ok {
                    self.popup.translation = res.text.clone();
                    self.popup.error.clear();
                    if !res.text.trim().is_empty() && !self.popup.from.is_empty() && !self.popup.to.is_empty() {
                        let hq = self.popup.query.clone(); let hf = self.popup.from.clone(); let ht = self.popup.to.clone(); let hres = res.text.clone(); self.add_history(&hq, &hres, &hf, &ht);
                    }
                } else if res.error == "missing_package" {
                    self.popup.error = "未安装该语言对的语言包".into();
                    self.popup.translation.clear();
                } else {
                    self.popup.error = format!("翻译失败：{}", res.error);
                    self.popup.translation.clear();
                }
                self.popup_resize_and_reposition(false, false);
                unsafe { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd, None, false); }
            } else if res.id == self.main_req_id {
                self.translating = false;
                let current = self.get_source_text();
                let same_input = res.req_text == current;
                let same_pair = res.from == self.source_lang && res.to == self.target_lang;
                if !same_input || !same_pair {
                    // A newer input is already pending; wait for its result.
                    continue;
                }
                if res.ok {
                    self.set_output_text(&res.text);
                    if !res.text.trim().is_empty() {
                        // Delay committing history until the input stays
                        // unchanged, so partial typing is not remembered.
                        self.pending_history = Some((res.req_text.clone(), res.text.clone(), res.from.clone(), res.to.clone()));
                        unsafe {
                            let _ = KillTimer(self.hwnd, TIMER_HISTORY);
                            let _ = SetTimer(self.hwnd, TIMER_HISTORY, 1500, None);
                        }
                    }
                } else {
                    self.pending_history = None;
                    unsafe { let _ = KillTimer(self.hwnd, TIMER_HISTORY); }
                    let msg = if res.error == "missing_package" {
                        "未安装该语言对的语言包，请点击右上角「语言包管理」安装。".to_string()
                    } else {
                        format!("翻译失败：{}", res.error)
                    };
                    self.set_output_text(&msg);
                }
                unsafe { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd, None, false); }
            }
        }
    }

    fn on_dict_result(&mut self) {
        while let Ok(res) = self.dict_rx.try_recv() {
            match res.target {
                DictTarget::Main => {
                    if res.query == self.dict_query {
                        self.dict_loading = false;
                        self.dict_result = Some(res.result);
                        self.dict_scroll = 0;
                    }
                }
                DictTarget::Popup => {
                    if res.query == self.popup.query {
                        self.popup.dict = Some(res.result);
                        self.popup_resize_and_reposition(false, false);
                    }
                }
            }
        }
        unsafe {
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd, None, false);
            if !self.hwnd_popup.0.is_null() && unsafe { IsWindowVisible(self.hwnd_popup).as_bool() } {
                let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_popup, None, false);
            }
        }
    }

    // Package management
    fn on_pkg_result(&mut self) {
        while let Ok(res) = self.pkg_rx.try_recv() {
            self.installing = None;
            self.reload_languages();
            self.trigger_pending();
            if !res.ok {
                let title = wide("安装失败");
                let body = wide(&format!("安装语言包时出错：{}", res.error));
                unsafe { let _ = MessageBoxW(self.hwnd, ptr_from_wide(&body), ptr_from_wide(&title), MB_OK | MB_ICONWARNING); }
            }
        }
        unsafe {
            if !self.hwnd_manage.0.is_null() { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_manage, None, false); }
            if !self.hwnd_download.0.is_null() { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_download, None, false); }
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd, None, false);
        }
    }

    fn on_index_result(&mut self) {
        while let Ok(res) = self.idx_rx.try_recv() {
            self.dl_loading = false;
            if res.ok {
                self.available = res.packages;
                self.dl_loaded = true;
                self.dl_error.clear();
            } else if self.dl_loaded && !self.available.is_empty() {
                // A manual refresh failed while a valid list is already on
                // screen: keep showing the existing list instead of replacing
                // it with the full-page error state.
                self.dl_error.clear();
            } else {
                self.dl_error = res.error;
            }
        }
        self.download_scroll = 0;
        unsafe {
            if !self.hwnd_download.0.is_null() { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_download, None, false); }
        }
    }

    pub fn fetch_index_async(&mut self, force: bool) {
        if self.dl_loading { return; }
        if !force {
            if let Some(dir) = argos_data_dir() {
                let p = dir.join("index.json");
                if let Ok(text) = fs::read_to_string(&p) {
                    if let Some(pkgs) = parse_available_index(&text) {
                        self.available = pkgs;
                        self.dl_loaded = true;
                        self.dl_error.clear();
                        self.dl_loading = false;
                        self.download_scroll = 0;
                        return;
                    }
                }
            }
        }
        self.dl_loading = true;
        self.dl_error.clear();
        let tx = self.idx_tx_clone();
        let hwnd_val = self.hwnd.0 as isize;
        thread::spawn(move || {
            // Try a CDN mirror first (much more reliable on networks where
            // raw.githubusercontent.com has certificate/connectivity issues),
            // then fall back to the GitHub raw URL.
            let urls = [
                "https://cdn.jsdelivr.net/gh/argosopentech/argospm-index@main/index.json",
                "https://raw.githubusercontent.com/argosopentech/argospm-index/main/index.json",
            ];
            let mut result = IndexResult { ok: false, error: String::new(), packages: Vec::new() };
            let mut last_err = String::new();
            for url in urls {
                match ureq::get(url).timeout(Duration::from_secs(12)).call() {
                    Ok(resp) => match resp.into_string() {
                        Ok(text) => {
                            if let Some(pkgs) = parse_available_index(&text) {
                                if let Some(dir) = argos_data_dir() {
                                    let _ = fs::create_dir_all(&dir);
                                    let _ = fs::write(dir.join("index.json"), &text);
                                }
                                result.ok = true;
                                result.packages = pkgs;
                                break;
                            } else {
                                last_err = "语言包索引格式无效".into();
                            }
                        }
                        Err(e) => last_err = format!("读取失败：{}", e),
                    },
                    Err(e) => last_err = format!("{}", e),
                }
            }
            if !result.ok {
                result.error = format!("获取语言包列表失败，请检查网络连接后重试。\n{}", last_err);
            }
            let _ = tx.send(result);
            post_msg(HWND(hwnd_val as *mut c_void), WM_INDEX_RESULT);
        });
    }
    fn idx_tx_clone(&self) -> Sender<IndexResult> { self.idx_tx2.clone() }

    fn install_available(&mut self, idx: usize) {
        if self.installing.is_some() { return; }
        let Some(pkg) = self.available.get(idx).cloned() else { return; };
        self.installing = Some((pkg.from_code.clone(), pkg.to_code.clone()));
        let tmp = env::temp_dir().join(format!("argos_meta_{}_{}.json", std::process::id(), idx));
        let _ = fs::write(&tmp, &pkg.raw);
        let tx = self.pkg_tx_clone();
        let hwnd_val = self.hwnd.0 as isize;
        thread::spawn(move || {
            let args = vec![tmp.to_string_lossy().to_string()];
            let res = run_packages_worker("install-json", &args);
            let _ = tx.send(res);
            post_msg(HWND(hwnd_val as *mut c_void), WM_PKG_RESULT);
        });
        unsafe { if !self.hwnd_download.0.is_null() { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_download, None, false); } }
    }
    fn pkg_tx_clone(&self) -> Sender<PkgResult> { self.pkg_tx2.clone() }

    fn install_local_files(&mut self) {
        unsafe {
            let mut buf = vec![0u16; 32768];
            let filter: Vec<u16> = "Argos 语言包 (*.argosmodel)\0*.argosmodel\0所有文件 (*.*)\0*.*\0\0".encode_utf16().collect();
            let title = wide("选择语言包文件");
            let init = wide(&env::var("USERPROFILE").unwrap_or_default());
            let mut ofn = OPENFILENAMEW::default();
            ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
            ofn.hwndOwner = self.hwnd_manage;
            ofn.lpstrFilter = PCWSTR(filter.as_ptr());
            ofn.lpstrFile = windows::core::PWSTR(buf.as_mut_ptr());
            ofn.nMaxFile = buf.len() as u32;
            ofn.lpstrTitle = PCWSTR(title.as_ptr());
            ofn.lpstrInitialDir = PCWSTR(init.as_ptr());
            ofn.Flags = OFN_ALLOWMULTISELECT | OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST;
            if !GetOpenFileNameW(&mut ofn).as_bool() {
                return;
            }
            // Parse single or multi-selection buffer.
            let mut parts: Vec<String> = Vec::new();
            let mut i = 0usize;
            while i < buf.len() {
                let start = i;
                while i < buf.len() && buf[i] != 0 { i += 1; }
                if i == start { break; }
                parts.push(String::from_utf16_lossy(&buf[start..i]));
                i += 1;
                if i >= buf.len() || buf[i] == 0 { break; }
            }
            let mut files: Vec<String> = Vec::new();
            if parts.len() == 1 {
                files.push(parts[0].clone());
            } else if parts.len() > 1 {
                let dir = PathBuf::from(&parts[0]);
                for name in &parts[1..] {
                    files.push(dir.join(name).to_string_lossy().to_string());
                }
            }
            if files.is_empty() { return; }
            let tx = self.pkg_tx_clone();
            let hwnd_val = self.hwnd.0 as isize;
            thread::spawn(move || {
                let mut ok = true;
                let mut err = String::new();
                for f in files {
                    let r = run_packages_worker("install-file", &[f]);
                    if !r.ok { ok = false; err = r.error; break; }
                }
                let _ = tx.send(PkgResult { ok, error: err });
                post_msg(HWND(hwnd_val as *mut c_void), WM_PKG_RESULT);
            });
        }
    }

    fn uninstall_package(&mut self, idx: usize) {
        let Some(pkg) = self.installed.get(idx).cloned() else { return; };
        let Some(dir) = pkg.dir else { return; };
        let res = fs::remove_dir_all(&dir);
        if let Err(e) = res {
            let title = wide("卸载失败");
            let body = wide(&format!("删除语言包时出错：{}", e));
            unsafe { let _ = MessageBoxW(self.hwnd, ptr_from_wide(&body), ptr_from_wide(&title), MB_OK | MB_ICONWARNING); }
            return;
        }
        self.reload_languages();
        self.trigger_pending();
        self.manage_scroll = 0;
        unsafe {
            if !self.hwnd_manage.0.is_null() { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_manage, None, false); }
            if !self.hwnd_download.0.is_null() { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_download, None, false); }
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd, None, false);
        }
    }

    // Actions
    fn start_tts(&mut self, target: u8, text: String, lang: String) {
        let text = text.trim().to_string();
        if text.is_empty() || self.tts_loading.is_some() { return; }
        self.tts_loading = Some(target);
        self.tts_spin = 0;
        let _ = self.tts_tx.send(TtsReq { text, lang, target });
        unsafe {
            let _ = SetTimer(self.hwnd, TIMER_TTS, 80, None);
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd, None, false);
            if !self.hwnd_popup.0.is_null() && IsWindowVisible(self.hwnd_popup).as_bool() {
                let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_popup, None, false);
            }
        }
    }

    pub fn perform_action(&mut self, act: Action) {
        match act {
            Action::Minimize => unsafe { let _ = ShowWindow(self.hwnd, SW_MINIMIZE); },
            Action::CloseToTray => self.hide_to_tray(),
            Action::About => {
                let body = wide("Argos 翻译\n\n基于 Argos Translate 的本地离线神经机器翻译工具。\n支持中文、英语、日语、韩语等语言互译；\n语言包管理可下载或安装新的离线语言包。\n\n提示：词典释义来自在线词典，需要联网；翻译本身完全离线。");
                let title = wide("关于");
                unsafe { let _ = MessageBoxW(self.hwnd, ptr_from_wide(&body), ptr_from_wide(&title), MB_OK | MB_ICONINFORMATION); }
            }
            Action::Settings => self.open_settings(),
            Action::ManagePackages => self.open_manage(),
            Action::LangSource => {
                let just_closed = self.lang_closed_at.map(|t| t.elapsed() < Duration::from_millis(260) && self.lang_closed_source).unwrap_or(false);
                if unsafe { IsWindowVisible(self.hwnd_lang).as_bool() } && self.lang_is_source {
                    self.hide_lang();
                } else if just_closed {
                    self.lang_closed_at = None;
                } else if unsafe { IsWindowVisible(self.hwnd_lang).as_bool() } {
                    self.hide_lang();
                    self.open_lang(true);
                } else {
                    self.open_lang(true);
                }
            }
            Action::LangTarget => {
                let just_closed = self.lang_closed_at.map(|t| t.elapsed() < Duration::from_millis(260) && !self.lang_closed_source).unwrap_or(false);
                if unsafe { IsWindowVisible(self.hwnd_lang).as_bool() } && !self.lang_is_source {
                    self.hide_lang();
                } else if just_closed {
                    self.lang_closed_at = None;
                } else if unsafe { IsWindowVisible(self.hwnd_lang).as_bool() } {
                    self.hide_lang();
                    self.open_lang(false);
                } else {
                    self.open_lang(false);
                }
            }
            Action::SwapLang => {
                if !self.source_lang.is_empty() && !self.target_lang.is_empty() {
                    if self.auto_detect {
                        self.auto_detect = false;
                        self.last_detected = None;
                    }
                    self.manual_target = false;
                    std::mem::swap(&mut self.source_lang, &mut self.target_lang);
                    self.translate_now();
                    unsafe { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd, None, false); }
                }
            }
            Action::SpeakSource => {
                let text = self.get_source_text().trim().to_string();
                if !text.is_empty() {
                    let lang = self.source_lang.clone();
                    self.start_tts(TTS_MAIN_SOURCE, text, lang);
                }
            }
            Action::ClearInput => self.clear_input(),
            Action::SpeakOutput => {
                let text = self.output_text.trim().to_string();
                if !text.is_empty() && !self.translating && text != "翻译中…" {
                    let lang = self.target_lang.clone();
                    self.start_tts(TTS_MAIN_OUTPUT, text, lang);
                }
            }
            Action::CopyOutput => {
                let text = self.output_text.trim().to_string();
                if !text.is_empty() && text != "翻译中…" {
                    unsafe { clipboard_set_text_win32(&text); }
                    self.copy_main_reset = true;
                    unsafe { let _ = KillTimer(self.hwnd, TIMER_COPY); let _ = SetTimer(self.hwnd, TIMER_COPY, 1200, None); }
                    unsafe { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd, None, false); }
                }
            }
            Action::History(idx) => {
                if let Some(h) = self.history.get(idx).cloned() {
                    if !h.from_code.is_empty() && self.lang_installed(&h.from_code) {
                        self.source_lang = h.from_code.clone();
                    }
                    if !h.to_code.is_empty() && self.lang_installed(&h.to_code) {
                        self.target_lang = h.to_code.clone();
                    }
                    self.auto_detect = false;
                    self.last_detected = None;
                    self.manual_target = false;
                    self.set_source_text(&h.input);
                    if !h.output.is_empty() {
                        self.set_output_text(&h.output);
                    }
                }
            }
            Action::ClearHistory => {
                if self.history.is_empty() { return; }
                let title = wide("清空历史");
                let body = wide("确定要清空全部翻译历史吗？");
                let r = unsafe { MessageBoxW(self.hwnd, ptr_from_wide(&body), ptr_from_wide(&title), MB_YESNO) };
                if r == IDYES {
                    self.history.clear();
                    self.save_history();
                    self.hist_scroll = 0;
                    unsafe { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd, None, false); }
                }
            }
            Action::DictWord(w) => {
                let w = w.trim().to_string();
                if w.is_empty() { return; }
                if w.to_lowercase() == self.get_source_text().trim().to_lowercase() { return; }
                if let Some((src, tgt)) = self.resolve_languages_for_text(&w) {
                    self.auto_detect = false;
                    self.last_detected = None;
                    self.manual_target = false;
                    self.source_lang = src;
                    self.target_lang = tgt;
                }
                self.set_source_text(&w);
            }
            Action::PopupPin => self.toggle_pin(),
            Action::PopupClose => self.hide_popup(),
            Action::PopupSpeakSource => {
                let t = self.popup.query.trim().to_string();
                if !t.is_empty() {
                    let lang = self.popup.from.clone();
                    self.start_tts(TTS_POPUP_SOURCE, t, lang);
                }
            }
            Action::PopupSpeakTarget => {
                let t = self.popup.translation.trim().to_string();
                if !t.is_empty() {
                    let lang = self.popup.to.clone();
                    self.start_tts(TTS_POPUP_TARGET, t, lang);
                }
            }
            Action::PopupCopy => {
                let t = if !self.popup.translation.trim().is_empty() { self.popup.translation.trim().to_string() } else if self.popup.loading { String::new() } else { self.popup.query.trim().to_string() };
                if !t.is_empty() && !self.popup.error.starts_with("翻译") {
                    unsafe { clipboard_set_text_win32(&t); }
                    self.copy_popup_reset = true;
                    unsafe { let _ = KillTimer(self.hwnd, TIMER_COPY); let _ = SetTimer(self.hwnd, TIMER_COPY, 1200, None); }
                    unsafe { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_popup, None, false); }
                }
            }
            Action::PopupEntry(w) => self.popup_switch_word(&w),
            Action::LangSelect { source, code } => {
                self.hide_lang();
                self.select_language(source, &code);
            }
            Action::SettingsDone => unsafe {
                if self.hotkey_capturing { self.cancel_hotkey_capture(); }
                let _ = ShowWindow(self.hwnd_settings, SW_HIDE);
            }
            Action::HotkeyCapture => unsafe {
                if self.hotkey_capturing { self.cancel_hotkey_capture(); } else { self.start_hotkey_capture(); }
            },
            Action::HotkeyReset => unsafe { self.reset_hotkey_default(); },
            Action::ToggleAutostart => {
                let new_val = !self.autostart;
                if set_autostart(new_val) {
                    self.autostart = new_val;
                } else {
                    let title = wide("设置失败");
                    let body = wide("无法修改开机启动项，请检查当前用户权限后重试。");
                    unsafe { let _ = MessageBoxW(self.hwnd_settings, ptr_from_wide(&body), ptr_from_wide(&title), MB_OK | MB_ICONWARNING); }
                }
                unsafe { if !self.hwnd_settings.0.is_null() { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_settings, None, false); } }
            }
            Action::ManageDownload => self.open_download(),
            Action::ManageInstallLocal => self.install_local_files(),
            Action::ManageUninstall(idx) => self.uninstall_package(idx),
            Action::ManageReadme(idx) => {
                if let Some(pkg) = self.installed.get(idx).cloned() {
                    let mut desc = pkg.readme.trim().to_string();
                    if desc.is_empty() { desc = "该语言包没有提供详细说明。".into(); }
                    let title = format!("语言包说明 - {} → {}", self.lang_name(&pkg.from_code), self.lang_name(&pkg.to_code));
                    let tw = wide(&title);
                    let bw = wide(&desc);
                    unsafe { let _ = MessageBoxW(self.hwnd_manage, ptr_from_wide(&bw), ptr_from_wide(&tw), MB_OK | MB_ICONINFORMATION); }
                }
            }
            Action::DownloadRefresh => { self.fetch_index_async(true); unsafe { if !self.hwnd_download.0.is_null() { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_download, None, false); } } }
            Action::DownloadRetry => { self.fetch_index_async(true); unsafe { if !self.hwnd_download.0.is_null() { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_download, None, false); } } }
            Action::DownloadReadme(idx) => {
                if let Some(pkg) = self.available.get(idx).cloned() {
                    let desc = format!("{} → {}", self.lang_name(&pkg.from_code), self.lang_name(&pkg.to_code));
                    let title = format!("语言包说明 - {} → {}", self.lang_name(&pkg.from_code), self.lang_name(&pkg.to_code));
                    let tw = wide(&title);
                    let bw = wide(&desc);
                    unsafe { let _ = MessageBoxW(self.hwnd_download, ptr_from_wide(&bw), ptr_from_wide(&tw), MB_OK | MB_ICONINFORMATION); }
                }
            }
            Action::DownloadInstall(idx) => self.install_available(idx),
        }
        unsafe {
            if !self.hwnd.0.is_null() { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd, None, false); }
            if !self.hwnd_popup.0.is_null() && unsafe { IsWindowVisible(self.hwnd_popup).as_bool() } { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_popup, None, false); }
        }
    }

    fn select_language(&mut self, source: bool, code: &str) {
        if source {
            if code == "__auto__" {
                self.auto_detect = true;
                self.manual_target = false;
                self.last_detected = None;
                let text = self.get_source_text();
                self.apply_auto_languages(&text);
                self.translate_now();
                return;
            }
            if !self.lang_installed(code) { return; }
            if !self.auto_detect && self.source_lang == code { return; }
            self.auto_detect = false;
            self.last_detected = None;
            if self.target_lang == code {
                let old = self.source_lang.clone();
                self.source_lang = code.to_string();
                self.target_lang = old;
            } else {
                self.source_lang = code.to_string();
            }
            self.manual_target = false;
        } else {
            if code == "__auto__" || !self.lang_installed(code) { return; }
            if self.target_lang == code { return; }
            if self.source_lang == code {
                let old = self.target_lang.clone();
                self.target_lang = code.to_string();
                self.source_lang = old;
                self.auto_detect = false;
                self.last_detected = None;
                self.manual_target = false;
            } else {
                self.target_lang = code.to_string();
                if self.auto_detect { self.manual_target = true; }
            }
        }
        self.translate_now();
    }

    pub fn open_lang(&mut self, is_source: bool) {
        self.lang_is_source = is_source;
        self.lang_query.clear();
        self.lang_scroll = 0;
        self.lang_hover = None;
        self.lang_updating = true;
        if !self.hwnd_lang_search.0.is_null() {
            Self::set_edit_text(self.hwnd_lang_search, "");
        }
        self.lang_updating = false;
        unsafe {
            if !self.hwnd_lang_search.0.is_null() { let _ = InvalidateRect(self.hwnd_lang_search, None, true); }
        }
        let anchor_client = if is_source { self.main_src_pill_rc } else { self.main_tgt_pill_rc };
        let mut anchor = anchor_client;
        unsafe {
            let mut tl = POINT { x: anchor_client.left, y: anchor_client.top };
            let mut br = POINT { x: anchor_client.right, y: anchor_client.bottom };
            let _ = ClientToScreen(self.hwnd, &mut tl);
            let _ = ClientToScreen(self.hwnd, &mut br);
            anchor = RECT { left: tl.x, top: tl.y, right: br.x, bottom: br.y };
        }
        let w = self.s(500);
        let h = self.s(360);
        let mut px = anchor.left;
        let mut py = anchor.bottom + self.s(10);
        let wa = work_area();
        if px + w > wa.right - self.s(8) { px = (wa.right - w - self.s(8)).max(wa.left + self.s(8)); }
        if py + h > wa.bottom - self.s(8) { py = (wa.bottom - h - self.s(8)).max(wa.top + self.s(8)); }
        unsafe {
            if self.hwnd_lang.0.is_null() { return; }
            let rgn = windows::Win32::Graphics::Gdi::CreateRoundRectRgn(0, 0, w + 1, h + 1, self.s(32), self.s(32));
            let _ = SetWindowRgn(self.hwnd_lang, rgn, true);
            let _ = SetWindowPos(self.hwnd_lang, HWND_TOPMOST, px, py, w, h, SWP_SHOWWINDOW);
            let _ = ShowWindow(self.hwnd_lang, SW_SHOW);
            let _ = SetForegroundWindow(self.hwnd_lang);
            self.layout_lang_search();
            let _ = SetFocus(self.hwnd_lang_search);
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_lang, None, false);
        }
    }
    pub fn hide_lang(&mut self) {
        if unsafe { IsWindowVisible(self.hwnd_lang).as_bool() } {
            self.lang_closed_at = Some(Instant::now());
            self.lang_closed_source = self.lang_is_source;
        }
        unsafe { if !self.hwnd_lang.0.is_null() { let _ = ShowWindow(self.hwnd_lang, SW_HIDE); } }
    }
    pub fn layout_lang_search(&self) {
        if self.hwnd_lang_search.0.is_null() { return; }
        unsafe {
            let x = self.s(18);
            // Keep the single-line EDIT shorter than the painted backdrop and
            // vertically centered inside it: Win32 draws single-line EDIT text
            // near its top edge, which otherwise leaves the caret visibly high.
            // EDIT 内部默认在顶部留白，因此比绘制底框多下移 2px，文字/光标才与底框中线对齐
            let y = self.s(58) + self.s(10);
            let w = self.s(464);
            let h = self.s(24);
            let _ = MoveWindow(self.hwnd_lang_search, x, y, w, h, true);
            let rgn = windows::Win32::Graphics::Gdi::CreateRoundRectRgn(0, 0, w + 1, h + 1, self.s(12), self.s(12));
            let _ = SetWindowRgn(self.hwnd_lang_search, rgn, true);
        }
    }
    pub fn layout_dl_search(&self) {
        if self.hwnd_dl_search.0.is_null() || self.hwnd_download.0.is_null() { return; }
        unsafe {
            let mut rc = RECT::default();
            let _ = GetClientRect(self.hwnd_download, &mut rc);
            let x = self.s(28);
            let y = self.s(97);
            let w = rc.right - self.s(28) - self.s(28) - self.s(180) - self.s(12);
            let h = self.s(42);
            // Shrink the EDIT height and center it within the painted 42px box
            // so caret and placeholder share the same vertical center.
            let edit_h = self.s(24);
            let edit_y = y + (h - edit_h) / 2;
            let rw = w.max(50) - self.s(4);
            let _ = MoveWindow(self.hwnd_dl_search, x + self.s(2), edit_y, rw, edit_h, true);
            let rh = edit_h;
            let rgn = windows::Win32::Graphics::Gdi::CreateRoundRectRgn(0, 0, rw + 1, rh + 1, self.s(12), self.s(12));
            let _ = SetWindowRgn(self.hwnd_dl_search, rgn, true);
        }
    }
    pub fn on_lang_query_changed(&mut self) {
        if self.lang_updating { return; }
        self.lang_query = Self::get_edit_text(self.hwnd_lang_search).trim().to_lowercase();
        self.lang_scroll = 0;
        unsafe {
            let _ = InvalidateRect(self.hwnd_lang_search, None, true);
            let _ = InvalidateRect(self.hwnd_lang, None, false);
        }
    }
    pub fn on_dl_query_changed(&mut self) {
        self.dl_query = Self::get_edit_text(self.hwnd_dl_search).trim().to_lowercase();
        self.download_scroll = 0;
        unsafe {
            let _ = InvalidateRect(self.hwnd_dl_search, None, true);
            if !self.hwnd_download.0.is_null() { let _ = InvalidateRect(self.hwnd_download, None, false); }
        }
    }

    pub fn open_settings(&mut self) {
        self.autostart = get_autostart();
        unsafe {
            if self.hotkey_capturing { self.cancel_hotkey_capture(); }
            if !self.hotkey_registered {
                if self.register_hotkey() {
                    self.hotkey_error.clear();
                } else {
                    self.hotkey_error = "当前快捷键注册失败，可能已被其他程序占用，请重新设置".into();
                }
            }
            if self.hwnd_settings.0.is_null() { return; }
            center_window_over(self.hwnd_settings, self.hwnd);
            let _ = ShowWindow(self.hwnd_settings, SW_SHOWNORMAL);
            let _ = SetForegroundWindow(self.hwnd_settings);
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_settings, None, false);
        }
    }
    pub fn open_manage(&mut self) {
        self.reload_installed();
        self.manage_scroll = 0;
        self.manage_hover = None;
        unsafe {
            if self.hwnd_manage.0.is_null() { return; }
            center_window_over(self.hwnd_manage, self.hwnd);
            let _ = ShowWindow(self.hwnd_manage, SW_SHOWNORMAL);
            let _ = SetForegroundWindow(self.hwnd_manage);
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_manage, None, false);
        }
    }
    pub fn open_download(&mut self) {
        self.dl_loading = false;
        self.download_scroll = 0;
        self.download_hover = None;
        self.reload_installed();
        if !self.dl_loaded {
            if let Some(dir) = argos_data_dir() {
                if let Ok(text) = fs::read_to_string(dir.join("index.json")) {
                    if let Some(pkgs) = parse_available_index(&text) {
                        self.available = pkgs;
                        self.dl_loaded = true;
                        self.dl_error.clear();
                    }
                }
            }
        }
        unsafe {
            if self.hwnd_download.0.is_null() { return; }
            center_window_over(self.hwnd_download, self.hwnd);
            let _ = ShowWindow(self.hwnd_download, SW_SHOWNORMAL);
            let _ = SetForegroundWindow(self.hwnd_download);
            self.layout_dl_search();
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_download, None, false);
        }
        if !self.dl_loaded || !self.dl_error.is_empty() {
            self.fetch_index_async(false);
        }
    }

    // Tray / hide
    pub fn add_tray_icon(&mut self) {
        unsafe {
            let mut nid = NOTIFYICONDATAW::default();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = self.hwnd;
            nid.uID = 1;
            nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            nid.uCallbackMessage = WM_TRAY;
            nid.hIcon = self.icon;
            let tip = wide("Argos 翻译 · 划词翻译运行中");
            for (i, v) in tip.iter().take(127).enumerate() { nid.szTip[i] = *v; }
            if Shell_NotifyIconW(NIM_ADD, &nid).as_bool() { self.tray_added = true; }
        }
    }
    fn show_tray_message(&self) {
        unsafe {
            let mut nid = NOTIFYICONDATAW::default();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = self.hwnd;
            nid.uID = 1;
            nid.uFlags = NIF_INFO;
            nid.dwInfoFlags = NIIF_INFO;
            let title = wide("Argos 翻译");
            let body = wide("已最小化到托盘，划词翻译仍在运行。\n点击托盘图标可重新打开，右键可退出程序。");
            for (i, v) in title.iter().take(63).enumerate() { nid.szInfoTitle[i] = *v; }
            for (i, v) in body.iter().take(255).enumerate() { nid.szInfo[i] = *v; }
            let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }
    pub fn hide_to_tray(&mut self) {
        if self.popup.visible && !self.popup.pinned { self.hide_popup(); }
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
        if self.tray_added {
            use std::sync::atomic::AtomicBool;
            static SHOWN: AtomicBool = AtomicBool::new(false);
            if !SHOWN.swap(true, Ordering::Relaxed) {
                self.show_tray_message();
            }
        }
    }
    pub fn show_main_window(&mut self) {
        // Activate and raise the main window while the popup is still visible:
        // hiding the foreground popup first leaves Windows' foreground/focus
        // pointer on the hidden window, after which activation calls fail.
        unsafe { force_foreground(self.hwnd); }
        if self.popup.visible && !self.popup.pinned { self.hide_popup(); }
        if unsafe { IsWindowVisible(self.hwnd_lang).as_bool() } { self.hide_lang(); }
        unsafe {
            if !self.popup.pinned { let _ = SetFocus(self.hwnd); }
            let _ = InvalidateRect(self.hwnd, None, false);
            let _ = UpdateWindow(self.hwnd);
        }
    }
    pub fn quit(&mut self) {
        unsafe {
            if self.tray_added {
                let mut nid = NOTIFYICONDATAW::default();
                nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = self.hwnd;
                nid.uID = 1;
                let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
            }
            for h in [self.hwnd_popup, self.hwnd_lang, self.hwnd_settings, self.hwnd_manage, self.hwnd_download] {
                if !h.0.is_null() { let _ = DestroyWindow(h); }
            }
            let _ = PostQuitMessage(0);
        }
    }

    // Popup logic
    pub fn trigger_popup_capture(&mut self) {
        self.capture_pos = unsafe {
            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            (pt.x, pt.y)
        };
        if let Ok(mut g) = self.capture.lock() { *g = None; }
        let cap = self.capture.clone();
        let hot_vk = self.hotkey_vk as u16;
        thread::spawn(move || {
            // Wait briefly for the user to release the activation shortcut so
            // the synthetic Ctrl+C is not polluted by Alt/Ctrl still held down.
            for _ in 0..80 {
                let any_down = unsafe {
                    [0x10u16, 0x11, 0x12, 0x5B, 0x5C, hot_vk]
                        .iter()
                        .any(|&vk| (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0)
                };
                if !any_down { break; }
                thread::sleep(Duration::from_millis(10));
            }
            thread::sleep(Duration::from_millis(15));
            let seq_before = unsafe { GetClipboardSequenceNumber() };
            send_ctrl_c(false);
            thread::sleep(Duration::from_millis(140));
            let mut seq_after = unsafe { GetClipboardSequenceNumber() };
            if seq_after == seq_before {
                thread::sleep(Duration::from_millis(120));
                send_ctrl_c(true);
                thread::sleep(Duration::from_millis(150));
                seq_after = unsafe { GetClipboardSequenceNumber() };
            }
            let text = unsafe { clipboard_text_win32() };
            if let Ok(mut guard) = cap.lock() {
                *guard = Some(CaptureResult { seq_changed: seq_after != seq_before, text });
            }
        });
        unsafe { let _ = SetTimer(self.hwnd, TIMER_POLL, 120, None); }
    }

    pub fn poll_capture(&mut self) -> bool {
        let ready = self.capture.lock().map(|g| g.is_some()).unwrap_or(false);
        if !ready { return false; }
        let res = self.capture.lock().ok().and_then(|mut g| g.take());
        unsafe { let _ = KillTimer(self.hwnd, TIMER_POLL); }
        let mut text = String::new();
        let seq_changed = res.as_ref().map(|r| r.seq_changed).unwrap_or(false);
        if let Some(r) = res { text = r.text.trim().to_string(); }
        let lower = text.to_lowercase();
        if !seq_changed && !text.is_empty() && lower == self.last_popup_query.to_lowercase() {
            text.clear();
        }
        let (x, y) = self.capture_pos;
        if text.is_empty() {
            self.show_popup("", x, y);
        } else {
            self.show_popup(&text, x, y);
        }
        true
    }

    pub fn show_popup(&mut self, text: &str, x: i32, y: i32) {
        let text = text.trim().to_string();
        let pinned_before = if self.popup.visible { self.popup.pinned } else { false };
        self.popup.query = text.clone();
        self.popup.translation.clear();
        self.popup.error.clear();
        self.popup.dict = None;
        self.popup.loading = false;
        self.popup.visible = true;
        self.popup_dragging = false;
        self.popup.anchor = (x, y);
        self.popup.pinned = pinned_before;
        if !pinned_before { self.popup.user_moved = false; }
        self.copy_popup_reset = false;
        self.item_query_reset();
        if text.is_empty() {
            self.popup.from.clear();
            self.popup.to.clear();
            self.last_popup_query.clear();
        } else {
            let text: String = text.chars().take(1200).collect();
            self.popup.query = text.clone();
            self.last_popup_query = text.clone();
            if let Some((src, tgt)) = self.resolve_languages_for_text(&text) {
                let mut tgt = tgt;
                if !self.pair_installed(&src, &tgt) && src != "en" && tgt != "en" && self.pair_installed(&src, "en") {
                    tgt = "en".into();
                }
                self.popup.from = src.clone();
                self.popup.to = tgt.clone();
                if self.pair_installed(&src, &tgt) {
                    self.request_translation(text.clone(), src.clone(), tgt, true);
                } else {
                    self.popup.error = "未安装该语言对的语言包".into();
                    self.popup.translation.clear();
                }
                if text.chars().count() <= 80 && !text.contains('\n') {
                    self.popup.loading = true;
                    self.request_dictionary(text, DictTarget::Popup);
                }
            }
        }
        unsafe {
            if self.hwnd_popup.0.is_null() { return; }
            // Non-activating show: the popup must never become foreground or
            // take focus away from the window the user was using.
            self.popup_resize_and_reposition(true, true);
            let _ = ShowWindow(self.hwnd_popup, SW_SHOWNOACTIVATE);
            let _ = SetWindowPos(self.hwnd_popup, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW | SWP_NOACTIVATE);
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_popup, None, false);
        }
    }
    fn item_query_reset(&mut self) {
        self.popup_hover = None;
    }
    pub fn popup_resize_and_reposition(&mut self, reposition: bool, initial: bool) {
        if self.hwnd_popup.0.is_null() { return; }
        let hdc = unsafe { GetDC(self.hwnd_popup) };
        let h = unsafe { self.measure_popup_height(hdc) };
        unsafe { ReleaseDC(self.hwnd_popup, hdc); }
        let w = self.s(500);
        let wa = work_area();
        let gx = self.popup.anchor.0;
        let gy = self.popup.anchor.1;
        let mut px;
        let mut py;
        let should_reposition = !self.popup.pinned && (reposition || !self.popup.user_moved);
        if should_reposition || !self.popup.visible {
            px = gx + self.s(18);
            py = gy + self.s(22);
            if px + w > wa.right - self.s(8) { px = gx - w - self.s(14); }
            if py + h > wa.bottom - self.s(8) { py = wa.bottom - h - self.s(8); }
            px = px.max(wa.left + self.s(8)).min(wa.right - w - self.s(8));
            py = py.max(wa.top + self.s(8));
        } else {
            let mut rc = RECT::default();
            unsafe { let _ = GetWindowRect(self.hwnd_popup, &mut rc); }
            px = rc.left;
            py = rc.top;
            px = px.max(wa.left + self.s(8)).min(wa.right - w - self.s(8));
            py = py.max(wa.top + self.s(8)).min(wa.bottom - h - self.s(8));
        }
        self.popup.height = h;
        self.popup.rect = RECT { left: px, top: py, right: px + w, bottom: py + h };
        unsafe {
            let rgn = windows::Win32::Graphics::Gdi::CreateRoundRectRgn(0, 0, w + 1, h + 1, self.s(28), self.s(28));
            let _ = SetWindowRgn(self.hwnd_popup, rgn, true);
            let flags = SWP_NOACTIVATE | SWP_SHOWWINDOW;
            let _ = SetWindowPos(self.hwnd_popup, HWND_TOPMOST, px, py, w, h, flags);
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_popup, None, false);
        }
    }
    pub fn hide_popup(&mut self) {
        self.popup.visible = false;
        self.popup_dragging = false;
        self.popup.pinned = false;
        self.popup.user_moved = false;
        self.popup.loading = false;
        unsafe {
            // The popup is WS_EX_NOACTIVATE, so hiding it never leaves
            // foreground/activation/focus pointing at a hidden window.
            if !self.hwnd_popup.0.is_null() { let _ = ShowWindow(self.hwnd_popup, SW_HIDE); }
        }
    }
    pub fn toggle_pin(&mut self) {
        self.popup.pinned = !self.popup.pinned;
        unsafe {
            if !self.hwnd_popup.0.is_null() {
                let _ = SetWindowPos(self.hwnd_popup, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                let _ = windows::Win32::Graphics::Gdi::InvalidateRect(self.hwnd_popup, None, false);
            }
        }
    }
    pub fn popup_switch_word(&mut self, word: &str) {
        let word = word.trim().to_string();
        if word.is_empty() { return; }
        self.popup.query = word.clone();
        self.popup.translation.clear();
        self.popup.error.clear();
        self.popup.dict = None;
        self.popup.loading = false;
        self.copy_popup_reset = false;
        self.last_popup_query = word.clone();
        if let Some((src, tgt)) = self.resolve_languages_for_text(&word) {
            let mut tgt = tgt;
            if !self.pair_installed(&src, &tgt) && src != "en" && tgt != "en" && self.pair_installed(&src, "en") {
                tgt = "en".into();
            }
            self.popup.from = src.clone();
            self.popup.to = tgt.clone();
            if self.pair_installed(&src, &tgt) {
                self.request_translation(word.clone(), src, tgt, true);
            } else {
                self.popup.error = "未安装该语言对的语言包".into();
            }
            if word.chars().count() <= 80 && !word.contains('\n') {
                self.popup.loading = true;
                self.request_dictionary(word, DictTarget::Popup);
            }
        }
        self.popup_resize_and_reposition(false, false);
    }

    // Raw input / tray
    unsafe fn handle_raw_input(&mut self, lparam: LPARAM) {
        let mut size = 0u32;
        let hdr_size = 24u32;
        let raw_handle = windows::Win32::UI::Input::HRAWINPUT(lparam.0 as *mut c_void);
        let _ = GetRawInputData(raw_handle, RID_INPUT, None, &mut size, hdr_size);
        if size < 32 || size > 1024 { return; }
        let mut buf = vec![0u8; size as usize];
        let copied = GetRawInputData(raw_handle, RID_INPUT, Some(buf.as_mut_ptr() as *mut c_void), &mut size, hdr_size);
        if copied == 0 { return; }
        let dw_type = *(buf.as_ptr() as *const u32);
        if dw_type != 0 { return; }
        let flags = *(buf.as_ptr().add(28) as *const u16);
        // Global left-button observer: dismiss unpinned popup on outside click.
        // Selection translation is triggered by the global keyboard shortcut
        // (WM_HOTKEY) instead of the mouse forward side button.
        if flags & 0x0001 != 0 && self.popup.visible && !self.popup.pinned {
            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let rc = self.popup.rect;
            if pt.x < rc.left || pt.x >= rc.right || pt.y < rc.top || pt.y >= rc.bottom {
                self.hide_popup();
            }
        }
    }
    unsafe fn register_raw_input(&self) {
        let rid = RAWINPUTDEVICE {
            usUsagePage: 0x01,
            usUsage: 0x02,
            dwFlags: RAWINPUTDEVICE_FLAGS(RIDEV_INPUTSINK_CONST),
            hwndTarget: self.hwnd,
        };
        let _ = RegisterRawInputDevices(&[rid], std::mem::size_of::<RAWINPUTDEVICE>() as u32);
    }
    unsafe fn handle_tray_callback(&mut self, lparam: LPARAM) {
        let ev = (lparam.0 & 0xFFFF) as u32;
        if ev == WM_LBUTTONUP || ev == 0x0203 || ev == 0x0400 || ev == 0x0405 {
            self.show_main_window();
        } else if ev == WM_RBUTTONUP || ev == WM_CONTEXTMENU {
            let menu = CreatePopupMenu().unwrap_or_default();
            if !menu.0.is_null() {
                let s1 = wide("显示主界面");
                let s2 = wide("退出程序");
                let _ = AppendMenuW(menu, MF_STRING, TRAY_SHOW, ptr_from_wide(&s1));
                let _ = AppendMenuW(menu, MF_STRING, TRAY_QUIT, ptr_from_wide(&s2));
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                let _ = SetForegroundWindow(self.hwnd);
                let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, self.hwnd, None);
                let _ = DestroyMenu(menu);
                if cmd.0 != 0 {
                    let _ = PostMessageW(self.hwnd, WM_COMMAND, WPARAM(cmd.0 as usize), LPARAM(0));
                }
            }
        }
    }
}

fn run_packages_worker(mode: &str, args: &[String]) -> PkgResult {
    let Some(mut child) = start_python("packages_worker.py", &{
        let mut v = vec![mode.to_string()];
        v.extend(args.iter().cloned());
        v
    }) else {
        return PkgResult { ok: false, error: "找不到可用的 Python 后端".into() };
    };
    let mut out = String::new();
    if let Some(mut so) = child.stdout.take() {
        let _ = BufReader::new(&mut so).read_to_string(&mut out);
    }
    let ok_exit = child.wait().map(|s| s.success()).unwrap_or(false);
    for line in out.lines().rev() {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(line.trim()) {
            let ok = v.get("ok").and_then(|x| x.as_bool()).unwrap_or(false);
            let err = v.get("error").and_then(|x| x.as_str()).unwrap_or("").to_string();
            return PkgResult { ok: ok && ok_exit, error: err };
        }
    }
    PkgResult { ok: ok_exit, error: if ok_exit { String::new() } else { "安装失败".into() } }
}

fn center_window_over(hwnd: HWND, owner: HWND) {
    unsafe {
        let mut r = RECT::default();
        let mut o = RECT::default();
        let _ = GetWindowRect(hwnd, &mut r);
        let w = r.right - r.left;
        let h = r.bottom - r.top;
        let wa = work_area();
        let _ = GetWindowRect(owner, &mut o);
        let mut x = (o.left + o.right - w) / 2;
        let mut y = (o.top + o.bottom - h) / 2;
        x = x.max(wa.left + 12).min(wa.right - w - 12);
        y = y.max(wa.top + 12).min(wa.bottom - h - 12);
        let _ = SetWindowPos(hwnd, HWND_NOTOPMOST, x, y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

// ---------------------------------------------------------------------------
// Single instance
// ---------------------------------------------------------------------------
unsafe fn find_existing_main_window() -> Option<HWND> {
    let class_name = wide("ArgosRustMain");
    match FindWindowW(ptr_from_wide(&class_name), PCWSTR::null()) {
        Ok(h) if !h.0.is_null() => Some(h),
        _ => None,
    }
}

fn wake_existing_main(hwnd: HWND) {
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = ShowWindow(hwnd, SW_RESTORE);
        let _ = SetForegroundWindow(hwnd);
        let _ = PostMessageW(hwnd, WM_SHOW_MAIN, WPARAM(0), LPARAM(0));
    }
}

// Bring a window to the foreground even when the process does not currently
// own the foreground lock (e.g. invoked from a tray-icon callback). Without
// attaching to the foreground thread, SetForegroundWindow silently fails and
// keyboard focus can remain stuck on a hidden top-level window.
unsafe fn force_foreground(hwnd: HWND) {
    if hwnd.0.is_null() { return; }
    let fg = GetForegroundWindow();
    let fg_tid = GetWindowThreadProcessId(fg, None);
    let cur_tid = GetCurrentThreadId();
    let attached = fg_tid != 0 && fg_tid != cur_tid
        && AttachThreadInput(cur_tid, fg_tid, BOOL(1)).as_bool();
    let _ = ShowWindow(hwnd, SW_SHOW);
    let _ = ShowWindow(hwnd, SW_RESTORE);
    let _ = SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW);
    let _ = SetWindowPos(hwnd, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW);
    let _ = BringWindowToTop(hwnd);
    let _ = SetActiveWindow(hwnd);
    let _ = SetForegroundWindow(hwnd);
    let _ = SetFocus(hwnd);
    if GetForegroundWindow() != hwnd {
        SwitchToThisWindow(hwnd, true);
    }
    if attached {
        let _ = AttachThreadInput(cur_tid, fg_tid, BOOL(0));
    }
    let _ = InvalidateRect(hwnd, None, false);
    let _ = UpdateWindow(hwnd);
}

// ---------------------------------------------------------------------------
// Window procedures
// ---------------------------------------------------------------------------
unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // Borderless WS_POPUP windows get MA_NOACTIVATEANDEAT/odd hit-testing from
    // DefWindowProc, which swallows the first mouse click. Handle explicitly.
    if msg == 0x0084 { return LRESULT(1); } // WM_NCHITTEST -> HTCLIENT
    if msg == 0x0021 {
        // WM_MOUSEACTIVATE. Popup is WS_EX_NOACTIVATE: never activate it and
        // never steal focus from the app the user is reading. Main window
        // activates like a normal window (MA_ACTIVATE).
        let ptr = APP_PTR.load(Ordering::Relaxed);
        if !ptr.is_null() {
            let app = &*ptr;
            if hwnd == app.hwnd_popup {
                return LRESULT(3); // MA_NOACTIVATE
            }
        }
        return LRESULT(1);
    }
    let ptr = APP_PTR.load(Ordering::Relaxed);
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let app = &mut *ptr;
    if app.hwnd.0.is_null() || hwnd == app.hwnd {
        if msg == WM_TRAY {
            app.handle_tray_callback(lparam);
            return LRESULT(0);
        }
        if msg == app.taskbar_created_msg && app.taskbar_created_msg != 0 {
            app.tray_added = false;
            app.add_tray_icon();
            return LRESULT(0);
        }
        return proc_main(app, hwnd, msg, wparam, lparam);
    }
    if hwnd == app.hwnd_popup && !app.hwnd_popup.0.is_null() {
        return proc_popup(app, hwnd, msg, wparam, lparam);
    }
    if hwnd == app.hwnd_lang && !app.hwnd_lang.0.is_null() {
        return proc_lang(app, hwnd, msg, wparam, lparam);
    }
    if !app.hwnd_settings.0.is_null() && hwnd == app.hwnd_settings {
        return proc_aux(app, hwnd, msg, wparam, lparam, 0);
    }
    if !app.hwnd_manage.0.is_null() && hwnd == app.hwnd_manage {
        return proc_aux(app, hwnd, msg, wparam, lparam, 1);
    }
    if !app.hwnd_download.0.is_null() && hwnd == app.hwnd_download {
        return proc_aux(app, hwnd, msg, wparam, lparam, 2);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn edit_subclass_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let ptr = APP_PTR.load(Ordering::Relaxed);
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let app = &mut *ptr;
    let is_src = hwnd == app.hwnd_src;
    let is_out = hwnd == app.hwnd_out;
    let is_lang_search = hwnd == app.hwnd_lang_search;
    let orig = if is_src { app.src_orig } else if is_out { app.out_orig } else if is_lang_search { app.lang_search_orig } else { app.dl_search_orig };
    // The output box is read-only and should not react to mouse clicks or show
    // a caret. Swallow mouse/focus messages so it behaves like a plain display.
    if is_out {
        match msg {
            WM_MOUSEMOVE => {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                app.update_out_hover(true);
                return LRESULT(0);
            }
            WM_MOUSELEAVE_C => {
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                let on = app.cursor_in_output_zone(pt);
                app.update_out_hover(on);
                return LRESULT(0);
            }
            WM_MOUSEWHEEL => {
                let delta = ((wparam.0 >> 16) & 0xFFFF) as i16 as i32;
                app.scroll_output_wheel(delta);
                return LRESULT(0);
            }
            WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK_C | WM_RBUTTONDOWN_C | WM_RBUTTONUP => {
                return LRESULT(0);
            }
            WM_SETCURSOR_C => return LRESULT(1),
            WM_SETFOCUS => {
                let _ = SetFocus(app.hwnd);
                return LRESULT(0);
            }
            _ => {}
        }
    }
    if is_src {
        if msg == WM_MOUSEMOVE {
            let mut p = POINT {
                x: (lparam.0 & 0xFFFF) as i16 as i32,
                y: ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
            };
            let _ = ClientToScreen(hwnd, &mut p);
            let on = app.cursor_in_output_zone(p);
            app.update_out_hover(on);
        } else if msg == WM_MOUSEWHEEL {
            let p = POINT {
                x: (lparam.0 & 0xFFFF) as i16 as i32,
                y: ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
            };
            if app.cursor_in_output_zone(p) {
                let delta = ((wparam.0 >> 16) & 0xFFFF) as i16 as i32;
                app.scroll_output_wheel(delta);
                return LRESULT(0);
            }
        }
    }
    // Standard edit shortcuts: Win32 EDIT does not implement Ctrl+A and its
    // built-in Ctrl+Z handling is unreliable in multiline controls.
    let ctrl = (GetAsyncKeyState(0x11) as u16 & 0x8000) != 0;
    let shift = (GetAsyncKeyState(0x10) as u16 & 0x8000) != 0;
    let edit_idx = if is_src { 0usize } else if is_lang_search { 1usize } else if hwnd == app.hwnd_dl_search { 2usize } else { 99usize };
    if msg == 0x0100 && ctrl { // WM_KEYDOWN
        match wparam.0 as u32 {
            0x41 => { // Ctrl+A: select all
                SendMessageW(hwnd, 0x00B1, WPARAM(0), LPARAM(-1));
                return LRESULT(0);
            }
            0x5A if !is_out && edit_idx < 3 => { // Ctrl+Shift+Z / Ctrl+Z
                app.apply_edit_undo_redo(edit_idx, shift);
                return LRESULT(0);
            }
            0x59 if !is_out && edit_idx < 3 => { // Ctrl+Y: redo
                app.apply_edit_undo_redo(edit_idx, true);
                return LRESULT(0);
            }
            0x58 if !is_out => { // Ctrl+X: cut
                SendMessageW(hwnd, 0x0300, WPARAM(0), LPARAM(0));
                return LRESULT(0);
            }
            0x43 => { // Ctrl+C: copy
                SendMessageW(hwnd, 0x0301, WPARAM(0), LPARAM(0));
                return LRESULT(0);
            }
            0x56 if !is_out => { // Ctrl+V: paste
                SendMessageW(hwnd, 0x0302, WPARAM(0), LPARAM(0));
                return LRESULT(0);
            }
            _ => {}
        }
    }
    if msg == 0x0102 && ctrl && (wparam.0 as u32) < 0x20 { // swallow control WM_CHAR
        return LRESULT(0);
    }
    // When the edit is empty and focused, first erase the entire client area
    // before the native EDIT paints its caret. This removes every pixel of the
    // unfocused placeholder instead of letting the caret repaint only part of
    // the old text and leave a clipped fragment behind.
    if msg == WM_PAINT && GetWindowTextLengthW(hwnd) == 0 && GetFocus() == hwnd {
        let hdc = GetDC(hwnd);
        if !hdc.0.is_null() {
            let mut cr = RECT::default();
            let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut cr);
            let brush = if is_lang_search { app.brushes.soft } else { app.brushes.card };
            let _ = FillRect(hdc, &cr, brush);
            let _ = ReleaseDC(hwnd, hdc);
        }
    }
    let result = CallWindowProcW(std::mem::transmute::<isize, WNDPROC>(orig), hwnd, msg, wparam, lparam);
    if msg == WM_SETFOCUS || msg == WM_KILLFOCUS {
        // Repaint the placeholder immediately when focus enters/leaves: show it
        // only while the edit is empty and unfocused (Edge-style search box).
        let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
    }
    if msg == WM_PAINT && GetWindowTextLengthW(hwnd) == 0 && GetFocus() != hwnd {
        let hdc = GetDC(hwnd);
        if !hdc.0.is_null() {
            let mut cr = RECT::default();
            let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut cr);
            let (ph, font, mut rc) = if is_src || is_out {
                let text = if is_src { "请输入您要翻译的文字或网址" } else { "译文将显示在这里…" };
                (text, app.fonts.body20, RECT { left: app.s(4), top: app.s(6), right: cr.right - app.s(4), bottom: cr.bottom })
            } else {
                let text = if is_lang_search { "搜索语言" } else { "搜索语言包，例如：日语、法语、英语…" };
                (text, app.fonts.body15, RECT { left: app.s(14), top: 0, right: cr.right - app.s(8), bottom: cr.bottom })
            };
            let old = SelectObject(hdc, HGDIOBJ(font.0));
            let _ = SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, C_PLACEHOLDER);
            let mut w: Vec<u16> = ph.encode_utf16().collect();
            let flags = if is_src || is_out { DT_LEFT | DT_SINGLELINE } else { DT_LEFT | DT_SINGLELINE | DT_VCENTER };
            let _ = DrawTextW(hdc, &mut w, &mut rc, DRAW_TEXT_FORMAT(flags));
            SelectObject(hdc, old);
            let _ = ReleaseDC(hwnd, hdc);
        }
    }
    result
}

unsafe fn paint_window_buffered(app: &mut AppState, hwnd: HWND, kind: u8) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rc = RECT::default();
    let _ = GetClientRect(hwnd, &mut rc);
    let mdc = CreateCompatibleDC(hdc);
    let bmp: HBITMAP = CreateCompatibleBitmap(hdc, rc.right.max(1), rc.bottom.max(1));
    let old = SelectObject(mdc, HGDIOBJ(bmp.0));
    match kind {
        0 => app.paint_main(mdc, rc),
        1 => app.paint_popup(mdc, rc),
        2 => app.paint_lang(mdc, rc),
        3 => app.paint_settings(mdc, rc),
        4 => app.paint_manage(mdc, rc),
        _ => app.paint_download(mdc, rc),
    }
    let _ = BitBlt(hdc, 0, 0, rc.right, rc.bottom, mdc, 0, 0, windows::Win32::Graphics::Gdi::SRCCOPY);
    SelectObject(mdc, old);
    let _ = DeleteObject(HGDIOBJ(bmp.0));
    let _ = DeleteDC(mdc);
    let _ = EndPaint(hwnd, &ps);
}

unsafe fn proc_main(app: &mut AppState, hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            app.hwnd = hwnd;
            app.setup_children();
            let _ = SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_BIG as usize), LPARAM(app.icon.0 as isize));
            let _ = SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_SMALL as usize), LPARAM(app.icon.0 as isize));
            app.add_tray_icon();
            app.register_raw_input();
            app.register_hotkey();
            LRESULT(0)
        }
        WM_PAINT => { paint_window_buffered(app, hwnd, 0); LRESULT(0) }
        WM_ERASEBKGND => LRESULT(1),
        WM_SIZE => {
            app.layout_children();
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_CTLCOLOREDIT | WM_CTLCOLORSTATIC => {
            let hdc = HDC(wparam.0 as *mut c_void);
            SetTextColor(hdc, C_TEXT);
            SetBkColor(hdc, C_CARD);
            let _ = SetBkMode(hdc, OPAQUE);
            return LRESULT(app.brushes.card.0 as isize);
        }
        WM_COMMAND => {
            let id = loword(wparam.0);
            let code = hiword(wparam.0 as isize);
            if id == IDC_SRC as u32 && code == EN_CHANGE {
                app.track_edit_text(0, app.get_source_text());
                app.on_source_changed();
            } else if id as usize == TRAY_SHOW {
                app.show_main_window();
            } else if id as usize == TRAY_QUIT {
                app.quit();
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if loword(wparam.0) == WA_ACTIVE as u32 {
                let changed = app.prune_history_today();
                if changed { app.save_history(); }
                if app.lang_closed_at.is_some() && app.lang_closed_at.unwrap().elapsed() > Duration::from_millis(500) {
                    app.lang_closed_at = None;
                }
                let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_SHOW_MAIN => { app.show_main_window(); LRESULT(0) }
        WM_TIMER => {
            let id = wparam.0;
            if id == TIMER_DEBOUNCE {
                let _ = KillTimer(hwnd, TIMER_DEBOUNCE);
                app.translate_now();
            } else if id == TIMER_DICT {
                let _ = KillTimer(hwnd, TIMER_DICT);
                app.lookup_main_dictionary();
            } else if id == TIMER_POLL {
                app.poll_capture();
            } else if id == TIMER_COPY {
                let _ = KillTimer(hwnd, TIMER_COPY);
                app.copy_main_reset = false;
                app.copy_popup_reset = false;
                let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
                if !app.hwnd_popup.0.is_null() && unsafe { IsWindowVisible(app.hwnd_popup).as_bool() } {
                    let _ = windows::Win32::Graphics::Gdi::InvalidateRect(app.hwnd_popup, None, false);
                }
            } else if id == TIMER_HISTORY {
                let _ = KillTimer(hwnd, TIMER_HISTORY);
                if let Some((input, output, from, to)) = app.pending_history.take() {
                    let cur = app.get_source_text();
                    if !app.translating && cur == input && !output.trim().is_empty() {
                        app.live_history = Some((input.trim().to_string(), from.clone(), to.clone()));
                        app.add_history(&input, &output, &from, &to);
                        let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
                    }
                }
            } else if id == TIMER_TTS {
                while let Ok(done_target) = app.tts_done_rx.try_recv() {
                    if app.tts_loading == Some(done_target) {
                        app.tts_loading = None;
                    }
                }
                if app.tts_loading.is_some() {
                    app.tts_spin = (app.tts_spin + 30) % 360;
                } else {
                    let _ = KillTimer(hwnd, TIMER_TTS);
                }
                let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
                if !app.hwnd_popup.0.is_null() && unsafe { IsWindowVisible(app.hwnd_popup).as_bool() } {
                    let _ = windows::Win32::Graphics::Gdi::InvalidateRect(app.hwnd_popup, None, false);
                }
            }
            LRESULT(0)
        }
        WM_INPUT => { app.handle_raw_input(lparam); LRESULT(0) }
        WM_HOTKEY => {
            if wparam.0 as i32 == HOTKEY_ID {
                app.trigger_popup_capture();
            }
            LRESULT(0)
        }
        WM_TRANS_RESULT => { app.on_trans_result(); LRESULT(0) }
        WM_DICT_RESULT => { app.on_dict_result(); LRESULT(0) }
        WM_PKG_RESULT => { app.on_pkg_result(); LRESULT(0) }
        WM_INDEX_RESULT => { app.on_index_result(); LRESULT(0) }
        WM_POLL_CAPTURE => { app.poll_capture(); LRESULT(0) }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            if app.out_scroll_dragging {
                let track = app.out_scroll_track;
                let thumb = app.out_scroll_thumb;
                let track_h = (track.bottom - track.top).max(1);
                let th = (thumb.bottom - thumb.top).max(1);
                let max_top = (track_h - th).max(0);
                if max_top > 0 && app.out_scroll_max_first > 0 {
                    let ny = (y - app.out_scroll_drag_off).clamp(track.top, track.top + max_top);
                    let target = ((ny - track.top) as i64 * app.out_scroll_max_first as i64 / max_top as i64) as i32;
                    let _ = app.scroll_output_to(target);
                }
                return LRESULT(0);
            }
            if app.main_dragging {
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                let mut rc = RECT::default();
                let _ = GetWindowRect(hwnd, &mut rc);
                let w = rc.right - rc.left;
                let h = rc.bottom - rc.top;
                let wa = work_area();
                let nx = (pt.x - app.main_drag_dx).max(wa.left - w + app.s(120)).min(wa.right - app.s(120));
                let ny = (pt.y - app.main_drag_dy).max(wa.top).min(wa.bottom - app.s(120));
                let _ = SetWindowPos(hwnd, HWND_TOP, nx, ny, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
                return LRESULT(0);
            }
            let mut sp = POINT { x, y };
            let _ = ClientToScreen(hwnd, &mut sp);
            let on = app.cursor_in_output_zone(sp);
            app.update_out_hover(on);
            let hit = AppState::hit_at(&app.main_hits, POINT { x, y });
            if hit != app.hover {
                app.hover = hit;
                let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            // Output scrollbar overlay lives in the card gutter to the right of
            // the read-only output EDIT; let the user drag its thumb or click
            // the track without touching the EDIT itself.
            if app.out_hover && app.out_scroll_max_first > 0 {
                let thumb = app.out_scroll_thumb;
                let track = app.out_scroll_track;
                let in_thumb = thumb.right > thumb.left && x >= thumb.left && x < thumb.right && y >= thumb.top && y < thumb.bottom;
                let in_track = track.right > track.left && x >= track.left && x < track.right && y >= track.top && y < track.bottom;
                if in_thumb {
                    app.out_scroll_dragging = true;
                    app.out_scroll_drag_off = y - thumb.top;
                    SetCapture(hwnd);
                    return LRESULT(0);
                }
                if in_track {
                    let page = app.out_scroll_visible.max(1);
                    let dir = if y < thumb.top { -page } else { page };
                    let _ = app.scroll_output_by(dir);
                    return LRESULT(0);
                }
            }
            if app.popup.visible && !app.popup.pinned { app.hide_popup(); }
            let hits = app.main_hits.clone();
            if let Some(act) = AppState::hit_at(&hits, POINT { x, y }) {
                app.perform_action(act);
            } else if y < app.s(78) {
                app.main_dragging = true;
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                let mut rc = RECT::default();
                let _ = GetWindowRect(hwnd, &mut rc);
                app.main_drag_dx = pt.x - rc.left;
                app.main_drag_dy = pt.y - rc.top;
                SetCapture(hwnd);
            } else {
                app.hide_lang();
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if app.out_scroll_dragging {
                app.out_scroll_dragging = false;
                let _ = ReleaseCapture();
                let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
                return LRESULT(0);
            }
            if app.main_dragging {
                app.main_dragging = false;
                let _ = ReleaseCapture();
            }
            LRESULT(0)
        }
        0x0215 => {
            app.main_dragging = false;
            app.out_scroll_dragging = false;
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let sp = POINT {
                x: (lparam.0 & 0xFFFF) as i16 as i32,
                y: ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
            };
            if app.cursor_in_output_zone(sp) {
                app.scroll_output_wheel(delta);
                return LRESULT(0);
            }
            if app.source_text.trim().is_empty() {
                let max_scroll = (app.hist_content_h - app.hist_view_h).max(0);
                app.hist_scroll = (app.hist_scroll - delta / 120 * app.s(52)).clamp(0, max_scroll);
            } else {
                let max_scroll = (app.dict_content_h - app.dict_view_h).max(0);
                app.dict_scroll = (app.dict_scroll - delta / 120 * app.s(52)).clamp(0, max_scroll);
            }
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_CONTEXTMENU | WM_RBUTTONUP => LRESULT(0),
        WM_CLOSE => { app.hide_to_tray(); LRESULT(0) }
        WM_DESTROY => {
            app.unregister_hotkey();
            let _ = KillTimer(hwnd, TIMER_DEBOUNCE);
            let _ = KillTimer(hwnd, TIMER_DICT);
            let _ = KillTimer(hwnd, TIMER_POLL);
            let _ = KillTimer(hwnd, TIMER_TTS);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn proc_popup(app: &mut AppState, hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => { paint_window_buffered(app, hwnd, 1); LRESULT(0) }
        WM_ERASEBKGND => LRESULT(1),
        WM_ACTIVATE => {
            if loword(wparam.0) == WA_INACTIVE as u32 && !app.popup.pinned && app.popup.visible {
                app.hide_popup();
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if app.popup_dragging {
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                let mut rc = RECT::default();
                let _ = GetWindowRect(hwnd, &mut rc);
                let w = rc.right - rc.left;
                let h = rc.bottom - rc.top;
                let wa = work_area();
                let nx = pt.x - app.popup_drag_dx;
                let ny = pt.y - app.popup_drag_dy;
                let nx = nx.max(wa.left).min(wa.right - w);
                let ny = ny.max(wa.top).min(wa.bottom - h);
                let _ = SetWindowPos(hwnd, HWND_TOPMOST, nx, ny, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
                app.popup.rect = RECT { left: nx, top: ny, right: nx + w, bottom: ny + h };
                return LRESULT(0);
            }
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let hits = app.popup_hits.clone();
            let hit = AppState::hit_at(&hits, POINT { x, y });
            if hit != app.popup_hover {
                app.popup_hover = hit;
                let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let hits = app.popup_hits.clone();
            if let Some(act) = AppState::hit_at(&hits, POINT { x, y }) {
                app.perform_action(act);
            } else if y < app.s(46) {
                app.popup.user_moved = true;
                app.popup_dragging = true;
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                let mut rc = RECT::default();
                let _ = GetWindowRect(hwnd, &mut rc);
                app.popup_drag_dx = pt.x - rc.left;
                app.popup_drag_dy = pt.y - rc.top;
                SetCapture(hwnd);
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if app.popup_dragging {
                app.popup_dragging = false;
                let _ = ReleaseCapture();
                let mut rc = RECT::default();
                let _ = GetWindowRect(hwnd, &mut rc);
                app.popup.rect = rc;
            }
            LRESULT(0)
        }
        0x0215 => { // WM_CAPTURECHANGED
            app.popup_dragging = false;
            LRESULT(0)
        }
        WM_MOVE => {
            let mut rc = RECT::default();
            let _ = GetWindowRect(hwnd, &mut rc);
            if app.popup.visible { app.popup.rect = rc; }
            LRESULT(0)
        }
        WM_DESTROY => LRESULT(0),
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn proc_lang(app: &mut AppState, hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => { paint_window_buffered(app, hwnd, 2); LRESULT(0) }
        WM_ERASEBKGND => LRESULT(1),
        WM_ACTIVATE => {
            if loword(wparam.0) == WA_INACTIVE as u32 && unsafe { IsWindowVisible(hwnd).as_bool() } {
                app.hide_lang();
            }
            LRESULT(0)
        }
        WM_CTLCOLOREDIT => {
            let hdc = HDC(wparam.0 as *mut c_void);
            SetTextColor(hdc, C_TEXT);
            SetBkColor(hdc, C_SOFT);
            let _ = SetBkMode(hdc, OPAQUE);
            return LRESULT(app.brushes.soft.0 as isize);
        }
        WM_COMMAND => {
            let id = loword(wparam.0);
            let code = hiword(wparam.0 as isize);
            if id == IDC_LANG_SEARCH as u32 && code == EN_CHANGE {
                app.track_edit_text(1, AppState::get_edit_text(app.hwnd_lang_search));
                app.on_lang_query_changed();
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let hits = app.lang_hits.clone();
            let hit = AppState::hit_at(&hits, POINT { x, y });
            if hit != app.lang_hover {
                app.lang_hover = hit;
                let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let mut cr = RECT::default();
            let _ = GetClientRect(hwnd, &mut cr);
            let w = cr.right.max(app.s(500));
            if x >= app.s(18) && x < w - app.s(18) && y >= app.s(58) && y < app.s(98) {
                let _ = SetFocus(app.hwnd_lang_search);
                return LRESULT(0);
            }
            let hits = app.lang_hits.clone();
            if let Some(act) = AppState::hit_at(&hits, POINT { x, y }) {
                app.perform_action(act);
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let view_h = app.s(360 - 123 - 16);
            let max_scroll = (app.lang_content_h - view_h).max(0);
            app.lang_scroll = (app.lang_scroll - delta / 120 * app.s(42)).clamp(0, max_scroll);
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_DESTROY => LRESULT(0),
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn proc_aux(app: &mut AppState, hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM, kind: u8) -> LRESULT {
    if kind == 0 && app.hotkey_capturing {
        if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
            let vk = wparam.0 as u32;
            if vk == 0x1B {
                app.cancel_hotkey_capture();
                return LRESULT(0);
            }
            let down = |k: i32| -> bool { (GetAsyncKeyState(k) as u16 & 0x8000) != 0 };
            let mut mods = 0u32;
            if down(0x11) { mods |= MOD_CONTROL.0; }
            if down(0x12) { mods |= MOD_ALT.0; }
            if down(0x10) { mods |= MOD_SHIFT.0; }
            if down(0x5B) || down(0x5C) { mods |= MOD_WIN.0; }
            app.apply_captured_hotkey(vk, mods);
            return LRESULT(0);
        }
        if msg == WM_KILLFOCUS {
            app.cancel_hotkey_capture();
            return LRESULT(0);
        }
    }
    match msg {
        WM_PAINT => {
            let k = match kind { 0 => 3, 1 => 4, _ => 5 };
            paint_window_buffered(app, hwnd, k);
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_SIZE => {
            if kind == 2 { app.layout_dl_search(); }
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_CTLCOLOREDIT => {
            let hdc = HDC(wparam.0 as *mut c_void);
            SetTextColor(hdc, C_TEXT);
            SetBkColor(hdc, C_CARD);
            let _ = SetBkMode(hdc, OPAQUE);
            return LRESULT(app.brushes.card.0 as isize);
        }
        WM_COMMAND => {
            let id = loword(wparam.0);
            let code = hiword(wparam.0 as isize);
            if kind == 2 && id == IDC_DL_SEARCH as u32 && code == EN_CHANGE {
                app.track_edit_text(2, AppState::get_edit_text(app.hwnd_dl_search));
                app.on_dl_query_changed();
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let pt = POINT { x, y };
            match kind {
                0 => {
                    let hit = AppState::hit_at(&app.settings_hits, pt);
                    if hit != app.settings_hover { app.settings_hover = hit; let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false); }
                }
                1 => {
                    let hit = AppState::hit_at(&app.manage_hits, pt);
                    if hit != app.manage_hover { app.manage_hover = hit; let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false); }
                }
                _ => {
                    let hit = AppState::hit_at(&app.download_hits, pt);
                    if hit != app.download_hover { app.download_hover = hit; let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false); }
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            if kind == 2 {
                // Make the full painted search box (including the vertical
                // padding around the shorter EDIT) clickable.
                let mut cr = RECT::default();
                let _ = GetClientRect(hwnd, &mut cr);
                let sw = cr.right - app.s(28) - app.s(28) - app.s(180) - app.s(12);
                if x >= app.s(28) && x < app.s(28) + sw && y >= app.s(97) && y < app.s(97) + app.s(42) {
                    let _ = SetFocus(app.hwnd_dl_search);
                    return LRESULT(0);
                }
            }
            let pt = POINT { x, y };
            let hits = match kind { 0 => app.settings_hits.clone(), 1 => app.manage_hits.clone(), _ => app.download_hits.clone() };
            if let Some(act) = AppState::hit_at(&hits, pt) {
                app.perform_action(act);
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xFFFF) as i16 as i32;
            match kind {
                1 => {
                    let max_scroll = (app.manage_content_h - app.manage_view_h).max(0);
                    app.manage_scroll = (app.manage_scroll - delta / 120 * app.s(56)).clamp(0, max_scroll);
                    let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
                }
                2 => {
                    let max_scroll = (app.download_content_h - app.download_view_h).max(0);
                    app.download_scroll = (app.download_scroll - delta / 120 * app.s(56)).clamp(0, max_scroll);
                    let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_GETMINMAXINFO => {
            let info = &mut *(lparam.0 as *mut MINMAXINFO);
            if kind == 1 {
                let (cw, ch) = (app.s(920), app.s(520));
                let mut rc = RECT { left: 0, top: 0, right: cw, bottom: ch };
                let style = WS_OVERLAPPEDWINDOW;
                let _ = AdjustWindowRectEx(&mut rc, style, false, windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(0));
                info.ptMinTrackSize.x = rc.right - rc.left;
                info.ptMinTrackSize.y = rc.bottom - rc.top;
            } else if kind == 2 {
                let (cw, ch) = (app.s(980), app.s(580));
                let mut rc = RECT { left: 0, top: 0, right: cw, bottom: ch };
                let style = WS_OVERLAPPEDWINDOW;
                let _ = AdjustWindowRectEx(&mut rc, style, false, windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(0));
                info.ptMinTrackSize.x = rc.right - rc.left;
                info.ptMinTrackSize.y = rc.bottom - rc.top;
            }
            LRESULT(0)
        }
        WM_CLOSE => { let _ = ShowWindow(hwnd, SW_HIDE); LRESULT(0) }
        WM_DESTROY => LRESULT(0),
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

impl AppState {
    pub fn hit_at(hits: &[(RECT, Action)], pt: POINT) -> Option<Action> {
        for (rc, act) in hits {
            if pt.x >= rc.left && pt.x < rc.right && pt.y >= rc.top && pt.y < rc.bottom {
                return Some(act.clone());
            }
        }
        None
    }

    unsafe fn setup_children(&mut self) {
        let hinst: HINSTANCE = GetModuleHandleW(None).map(|m| HINSTANCE(m.0)).unwrap_or_default();
        let class_edit = wide("EDIT");
        let blank = wide("");
        let src_style = WS_CHILD.0 | WS_VISIBLE.0 | ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN | ES_NOHIDESEL;
        let out_style = src_style | ES_READONLY;
        let src = CreateWindowExW(
            windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(0),
            ptr_from_wide(&class_edit), ptr_from_wide(&blank),
            windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(src_style),
            0, 0, 10, 10, self.hwnd,
            windows::Win32::UI::WindowsAndMessaging::HMENU(IDC_SRC as *mut c_void), hinst, None,
        ).unwrap_or_default();
        let out = CreateWindowExW(
            windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(0),
            ptr_from_wide(&class_edit), ptr_from_wide(&blank),
            windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(out_style),
            0, 0, 10, 10, self.hwnd,
            windows::Win32::UI::WindowsAndMessaging::HMENU(IDC_OUT as *mut c_void), hinst, None,
        ).unwrap_or_default();
        self.hwnd_src = src;
        self.hwnd_out = out;
        let src_orig = SetWindowLongPtrW(src, GWLP_WNDPROC, edit_subclass_proc as usize as isize);
        let out_orig = SetWindowLongPtrW(out, GWLP_WNDPROC, edit_subclass_proc as usize as isize);
        self.src_orig = src_orig;
        self.out_orig = out_orig;
        for h in [src, out] {
            if h.0.is_null() { continue; }
            let _ = SendMessageW(h, windows::Win32::UI::WindowsAndMessaging::WM_SETFONT, WPARAM(self.fonts.body20.0 as usize), LPARAM(1));
            let _ = SendMessageW(h, EM_SETLIMITTEXT, WPARAM(5000), LPARAM(0));
            let margins = (((self.s(4) & 0xFFFF) as isize) << 16) | (self.s(4) & 0xFFFF) as isize;
            let _ = SendMessageW(h, EM_SETMARGINS, WPARAM((EC_LEFTMARGIN | EC_RIGHTMARGIN) as usize), LPARAM(margins));
        }
        self.layout_children();
    }

    pub unsafe fn layout_children(&self) {
        if self.hwnd_src.0.is_null() || self.hwnd_out.0.is_null() { return; }
        let s = |v: i32| self.s(v);
        // Text areas: left/right columns of card, same as Python layout (60..545, 594..1080 at 1140 width)
        let left = s(60);
        let right = s(594);
        let col_r = s(1080) - s(594);
        let top = s(152);
        let h = s(210);
        let _ = MoveWindow(self.hwnd_src, left, top, col_r, h, true);
        let _ = MoveWindow(self.hwnd_out, right, top, col_r, h, true);
        // Give multiline EDIT controls the same top inset as the custom
        // placeholder so the caret and typed text line up with it vertically.
        let fmt_rc = RECT { left: 0, top: s(6), right: col_r, bottom: h };
        let _ = SendMessageW(self.hwnd_src, EM_SETRECT, WPARAM(0), LPARAM(&fmt_rc as *const RECT as isize));
        let _ = SendMessageW(self.hwnd_out, EM_SETRECT, WPARAM(0), LPARAM(&fmt_rc as *const RECT as isize));
    }

    pub fn get_popup_query_text(&self) -> String { self.popup.query.clone() }
}

fn register_window_class(hinst: HINSTANCE, name: &str, bg: HBRUSH, icon: HICON) {
    let name_w = wide(name);
    let wc = WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
        lpfnWndProc: Some(wndproc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinst,
        hIcon: icon,
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW).unwrap_or_default() },
        hbrBackground: bg,
        lpszMenuName: PCWSTR::null(),
        lpszClassName: ptr_from_wide(&name_w),
    };
    unsafe { RegisterClassW(&wc); }
}

fn create_native_window(hinst: HINSTANCE, class: &str, title: &str, client_w: i32, client_h: i32, style: windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE) -> HWND {
    let class_w = wide(class);
    let title_w = wide(title);
    let mut rc = RECT { left: 0, top: 0, right: client_w, bottom: client_h };
    unsafe {
        let _ = AdjustWindowRectEx(&mut rc, style, false, windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(0));
        CreateWindowExW(
            windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(WS_EX_APPWINDOW.0),
            ptr_from_wide(&class_w), ptr_from_wide(&title_w), style,
            0, 0, rc.right - rc.left, rc.bottom - rc.top,
            None, None, hinst, None,
        ).unwrap_or_default()
    }
}

fn main() {
    unsafe { let _ = SetProcessDPIAware(); }
    // Only one instance may run at a time. A second launch brings the existing
    // main window back (restoring it from tray/minimize) and exits immediately.
    let mutex_name = wide("Local\\ArgosTranslateRust_SingleInstance");
    let single_mutex = unsafe { CreateMutexW(None, BOOL(0), ptr_from_wide(&mutex_name)) };
    let already_running = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    if already_running {
        let mut existing = None;
        for _ in 0..100 {
            if let Some(h) = unsafe { find_existing_main_window() } {
                existing = Some(h);
                break;
            }
            thread::sleep(Duration::from_millis(50));
        }
        if let Some(h) = existing { wake_existing_main(h); }
        return;
    }
    let _single_instance_mutex = single_mutex.unwrap_or_default();
    if let Some(h) = unsafe { find_existing_main_window() } {
        // Covers an older build already running without the mutex.
        wake_existing_main(h);
        return;
    }
    let hinst: HINSTANCE = unsafe { GetModuleHandleW(None).map(|m| HINSTANCE(m.0)).unwrap_or_default() };
    let icon = load_app_icon();
    // Match the Python/PyQt version: fixed pixel layout (main window 1140x920).
    let scale = 1.0f32;
    let gp_token = unsafe {
        let mut token: usize = 0;
        let input = GdiplusStartupInput {
            GdiplusVersion: 1,
            DebugEventCallback: 0,
            SuppressBackgroundThread: false.into(),
            SuppressExternalCodecs: false.into(),
        };
        let _ = GdiplusStartup(&mut token, &input, std::ptr::null_mut());
        token
    };
    let brushes = unsafe {
        Brushes {
            bg: CreateSolidBrush(C_BG),
            card: CreateSolidBrush(C_CARD),
            soft: CreateSolidBrush(C_SOFT),
        }
    };
    let s = |v: i32| (v as f32 * scale).round() as i32;
    let fonts = unsafe {
        Fonts {
            logo30: make_font(s(30), 700, false, "Microsoft YaHei UI"),
            page25: make_font(s(25), 700, false, "Microsoft YaHei UI"),
            card17: make_font(s(17), 600, false, "Microsoft YaHei UI"),
            body20: make_font(s(22), 400, false, "Microsoft YaHei UI"),
            body16: make_font(s(16), 400, false, "Microsoft YaHei UI"),
            body15: make_font(s(15), 400, false, "Microsoft YaHei UI"),
            body15s: make_font(s(15), 600, false, "Microsoft YaHei UI"),
            body14: make_font(s(14), 400, false, "Microsoft YaHei UI"),
            body14s: make_font(s(14), 600, false, "Microsoft YaHei UI"),
            body14b: make_font(s(14), 700, false, "Microsoft YaHei UI"),
            body13: make_font(s(13), 400, false, "Microsoft YaHei UI"),
            dict30: make_font(s(30), 700, false, "Microsoft YaHei UI"),
            popup24: make_font(s(24), 700, false, "Microsoft YaHei UI"),
            popup21: make_font(s(21), 400, false, "Microsoft YaHei UI"),
            entry17b: make_font(s(17), 700, false, "Microsoft YaHei UI"),
        }
    };
    let (trans_tx, trans_req_rx) = mpsc::channel::<TransReq>();
    let (trans_res_tx, trans_res_rx) = mpsc::channel::<TransResult>();
    let (dict_tx, dict_req_rx) = mpsc::channel::<DictReq>();
    let (dict_res_tx, dict_res_rx) = mpsc::channel::<DictRes>();
    let (pkg_tx, pkg_rx) = mpsc::channel::<PkgResult>();
    let (idx_tx, idx_rx) = mpsc::channel::<IndexResult>();
    let (tts_done_tx, tts_done_rx) = mpsc::channel::<u8>();
    let tts_tx = spawn_tts_worker(tts_done_tx);

    register_window_class(hinst, "ArgosRustMain", brushes.bg, icon);
    register_window_class(hinst, "ArgosRustPopup", brushes.card, icon);
    register_window_class(hinst, "ArgosRustLang", brushes.card, icon);
    register_window_class(hinst, "ArgosRustSettings", brushes.bg, icon);
    register_window_class(hinst, "ArgosRustAux", brushes.bg, icon);

    let taskbar_msg = {
        let n = wide("TaskbarCreated");
        unsafe { RegisterWindowMessageW(ptr_from_wide(&n)) }
    };
    let mut state = Box::new(AppState {
        hwnd: HWND(null_mut()),
        hwnd_src: HWND(null_mut()),
        hwnd_out: HWND(null_mut()),
        hwnd_popup: HWND(null_mut()),
        hwnd_lang: HWND(null_mut()),
        hwnd_lang_search: HWND(null_mut()),
        hwnd_settings: HWND(null_mut()),
        hwnd_manage: HWND(null_mut()),
        hwnd_download: HWND(null_mut()),
        hwnd_dl_search: HWND(null_mut()),
        scale, fonts, brushes, icon, gp_token,
        languages: Vec::new(),
        auto_detect: true,
        source_lang: String::new(),
        target_lang: String::new(),
        manual_target: false,
        last_detected: None,
        source_text: String::new(),
        output_text: String::new(),
        translating: false,
        main_req_id: 0,
        popup_req_id: 0,
        copy_main_reset: false,
        copy_popup_reset: false,
        tts_loading: None,
        tts_spin: 0,
        out_hover: false,
        out_scroll_track: RECT::default(),
        out_scroll_thumb: RECT::default(),
        out_scroll_max_first: 0,
        out_scroll_visible: 0,
        out_scroll_dragging: false,
        out_scroll_drag_off: 0,
        dict_query: String::new(),
        dict_loading: false,
        dict_result: None,
        dict_scroll: 0,
        dict_content_h: 0,
        history: Vec::new(),
        pending_history: None,
        live_history: None,
        edit_hist: [EditHistory::default(), EditHistory::default(), EditHistory::default()],
        undo_applying: false,
        hist_scroll: 0,
        hist_content_h: 0,
        hist_view_h: 0,
        dict_view_h: 0,
        main_hits: Vec::new(),
        hover: None,
        main_src_pill_rc: RECT::default(),
        main_tgt_pill_rc: RECT::default(),
        popup_hits: Vec::new(),
        popup_hover: None,
        popup: PopupState::default(),
        popup_dragging: false,
        popup_drag_dx: 0,
        popup_drag_dy: 0,
        main_dragging: false,
        main_drag_dx: 0,
        main_drag_dy: 0,
        last_popup_query: String::new(),
        lang_hits: Vec::new(),
        lang_hover: None,
        lang_is_source: true,
        lang_query: String::new(),
        lang_scroll: 0,
        lang_content_h: 0,
        lang_updating: false,
        lang_closed_at: None,
        lang_closed_source: true,
        settings_hits: Vec::new(),
        settings_hover: None,
        autostart: false,
        hotkey_mods: DEFAULT_HOTKEY_MODS,
        hotkey_vk: DEFAULT_HOTKEY_VK,
        hotkey_registered: false,
        hotkey_capturing: false,
        hotkey_error: String::new(),
        manage_hits: Vec::new(),
        manage_hover: None,
        manage_scroll: 0,
        manage_content_h: 0,
        manage_view_h: 0,
        download_hits: Vec::new(),
        download_hover: None,
        download_scroll: 0,
        download_content_h: 0,
        download_view_h: 0,
        installed: Vec::new(),
        available: Vec::new(),
        dl_loaded: false,
        dl_loading: false,
        dl_error: String::new(),
        dl_query: String::new(),
        installing: None,
        translate_tx: trans_tx,
        trans_rx: trans_res_rx,
        dict_tx,
        dict_rx: dict_res_rx,
        tts_tx,
        tts_done_rx,
        pkg_rx,
        idx_rx,
        pkg_tx2: pkg_tx.clone(),
        idx_tx2: idx_tx.clone(),
        tray_added: false,
        taskbar_created_msg: taskbar_msg,
        capture: Arc::new(Mutex::new(None)),
        capture_pos: (0, 0),
        src_orig: 0,
        out_orig: 0,
        lang_search_orig: 0,
        dl_search_orig: 0,
    });
    state.load_history();
    state.load_config();
    state.reload_languages();
    let state_ptr = &mut *state as *mut AppState;
    APP_PTR.store(state_ptr, Ordering::Relaxed);

    let class_main = wide("ArgosRustMain");
    let title = wide("Argos 翻译");
    let w = s(1140);
    let h = s(920);
    let wa = work_area();
    let x = (wa.left + (wa.right - wa.left - w) / 2).max(wa.left);
    let y = (wa.top + (wa.bottom - wa.top - h) / 2).max(wa.top);
    let hwnd = unsafe {
        CreateWindowExW(
            windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(WS_EX_APPWINDOW.0),
            ptr_from_wide(&class_main), ptr_from_wide(&title),
            WINDOW_STYLE(WS_POPUP.0 | WS_MINIMIZEBOX.0 | WS_SYSMENU.0 | WS_CLIPCHILDREN.0),
            x, y, w, h, None, None, hinst, None,
        ).unwrap_or_default()
    };
    if hwnd.0.is_null() { return; }
    state.hwnd = hwnd;

    // Popup window
    let popup_title = wide("划词翻译");
    let popup = unsafe {
        CreateWindowExW(
            windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0),
            ptr_from_wide(&wide("ArgosRustPopup")), ptr_from_wide(&popup_title),
            windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(WS_POPUP.0),
            0, 0, s(500), s(160), None, None, hinst, None,
        ).unwrap_or_default()
    };
    state.hwnd_popup = popup;

    // Language popup window
    let lang_title = wide("选择语言");
    let lang = unsafe {
        CreateWindowExW(
            windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(WS_EX_TOOLWINDOW.0),
            ptr_from_wide(&wide("ArgosRustLang")), ptr_from_wide(&lang_title),
            WINDOW_STYLE(WS_POPUP.0 | WS_CLIPCHILDREN.0),
            0, 0, s(500), s(360), None, None, hinst, None,
        ).unwrap_or_default()
    };
    state.hwnd_lang = lang;
    // Search child edit in language popup
    unsafe {
        let hinst2: HINSTANCE = GetModuleHandleW(None).map(|m| HINSTANCE(m.0)).unwrap_or_default();
        let edit_class = wide("EDIT");
        let blank = wide("");
        let h = CreateWindowExW(
            windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(0),
            ptr_from_wide(&edit_class), ptr_from_wide(&blank),
            windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0),
            0, 0, 10, 10, lang,
            windows::Win32::UI::WindowsAndMessaging::HMENU(IDC_LANG_SEARCH as *mut c_void), hinst2, None,
        ).unwrap_or_default();
        state.hwnd_lang_search = h;
        if !h.0.is_null() {
            state.lang_search_orig = SetWindowLongPtrW(h, GWLP_WNDPROC, edit_subclass_proc as usize as isize);
            let _ = SendMessageW(h, windows::Win32::UI::WindowsAndMessaging::WM_SETFONT, WPARAM(state.fonts.body15.0 as usize), LPARAM(1));
            let margins = (((state.s(14) & 0xFFFF) as isize) << 16) | (state.s(14) & 0xFFFF) as isize;
            let _ = SendMessageW(h, EM_SETMARGINS, WPARAM((EC_LEFTMARGIN | EC_RIGHTMARGIN) as usize), LPARAM(margins));
        }
    }

    // Native dialog windows
    let settings = create_native_window(hinst, "ArgosRustSettings", "设置", s(540), s(400), WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU);
    state.hwnd_settings = settings;
    let manage = create_native_window(hinst, "ArgosRustAux", "语言包管理", s(1120), s(640), WINDOW_STYLE(WS_OVERLAPPEDWINDOW.0 | WS_CLIPCHILDREN.0));
    state.hwnd_manage = manage;
    let download = create_native_window(hinst, "ArgosRustAux", "下载语言包", s(1160), s(700), WINDOW_STYLE(WS_OVERLAPPEDWINDOW.0 | WS_CLIPCHILDREN.0));
    state.hwnd_download = download;
    unsafe {
        // Set icons for native windows (class icon already set, but ensure titlebar icon)
        for hw in [settings, manage, download] {
            if !hw.0.is_null() {
                let _ = SendMessageW(hw, WM_SETICON, WPARAM(ICON_BIG as usize), LPARAM(icon.0 as isize));
                let _ = SendMessageW(hw, WM_SETICON, WPARAM(ICON_SMALL as usize), LPARAM(icon.0 as isize));
            }
        }
        // Search child edit in download window
        let hinst2: HINSTANCE = GetModuleHandleW(None).map(|m| HINSTANCE(m.0)).unwrap_or_default();
        let edit_class = wide("EDIT");
        let blank = wide("");
        let dl_search = CreateWindowExW(
            windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(0),
            ptr_from_wide(&edit_class), ptr_from_wide(&blank),
            windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0),
            0, 0, 10, 10, download,
            windows::Win32::UI::WindowsAndMessaging::HMENU(IDC_DL_SEARCH as *mut c_void), hinst2, None,
        ).unwrap_or_default();
        state.hwnd_dl_search = dl_search;
        if !dl_search.0.is_null() {
            state.dl_search_orig = SetWindowLongPtrW(dl_search, GWLP_WNDPROC, edit_subclass_proc as usize as isize);
            let _ = SendMessageW(dl_search, windows::Win32::UI::WindowsAndMessaging::WM_SETFONT, WPARAM(state.fonts.body15.0 as usize), LPARAM(1));
            let margins = (((state.s(14) & 0xFFFF) as isize) << 16) | (state.s(14) & 0xFFFF) as isize;
            let _ = SendMessageW(dl_search, EM_SETMARGINS, WPARAM((EC_LEFTMARGIN | EC_RIGHTMARGIN) as usize), LPARAM(margins));
        }
    }

    spawn_translate_worker(hwnd, trans_req_rx, trans_res_tx);
    spawn_dict_worker(dict_req_rx, dict_res_tx, hwnd);
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = UpdateWindow(hwnd);
        let _ = SetForegroundWindow(hwnd);
        let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
    }
    let mut msg = MSG::default();
    loop {
        let ret = unsafe { GetMessageW(&mut msg, None, 0, 0) };
        if ret.0 <= 0 { break; }
        unsafe {
            let _ = TranslateMessage(&msg);
            let _ = DispatchMessageW(&msg);
        }
    }
    unsafe {
        let _ = APP_PTR.swap(null_mut(), Ordering::Relaxed);
        drop(Box::from_raw(state_ptr));
    }
}