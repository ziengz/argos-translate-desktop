// Global Raw Input helper for Argos Translate.
// Reports a long hold of the mouse FORWARD side button (button 5 / XBUTTON2)
// as soon as the hold time is reached, while the button is still physically down.
//
// Design note: this helper intentionally uses Raw Input instead of a
// low-level mouse hook (WH_MOUSE_LL). Raw Input never intercepts, blocks or
// delays normal mouse input, so this process can never freeze the desktop or
// make clicks stop working. It only observes the forward side button.
//
// Protocol on stdout:  LONG <x> <y>\n   (one line per long hold)
// Usage: argos_mouse_hook.exe [hold_ms] [parent_pid]

#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>

#define TIMER_HOLD   1
#define TIMER_PARENT 2
#define IDC_RAWINPUT 101

static DWORD g_hold_ms = 500;
static bool g_down = false;
static bool g_fired = false;
static HANDLE g_parent = NULL;
static HWND g_hwnd = NULL;

static void write_out(const char* text) {
    HANDLE h = GetStdHandle(STD_OUTPUT_HANDLE);
    if (h == NULL || h == INVALID_HANDLE_VALUE) return;
    DWORD len = (DWORD)strlen(text);
    if (len == 0) return;
    DWORD written = 0;
    WriteFile(h, text, len, &written, NULL);
}

static void fire_long_press() {
    if (g_fired) return;
    g_fired = true;
    POINT pt;
    if (!GetCursorPos(&pt)) {
        pt.x = 0;
        pt.y = 0;
    }
    char line[64];
    _snprintf(line, sizeof(line) - 1, "LONG %ld %ld\n", (long)pt.x, (long)pt.y);
    line[sizeof(line) - 1] = '\0';
    write_out(line);
}

static LRESULT CALLBACK WndProc(HWND hwnd, UINT msg, WPARAM wParam, LPARAM lParam) {
    switch (msg) {
    case WM_INPUT: {
        UINT size = 0;
        if (GetRawInputData((HRAWINPUT)lParam, RID_INPUT, NULL, &size,
                            sizeof(RAWINPUTHEADER)) == (UINT)-1) {
            break;
        }
        if (size == 0 || size > 256) break;
        BYTE buffer[256];
        UINT got = GetRawInputData((HRAWINPUT)lParam, RID_INPUT, buffer, &size,
                                   sizeof(RAWINPUTHEADER));
        if (got == (UINT)-1 || got == 0) break;
        RAWINPUT* raw = reinterpret_cast<RAWINPUT*>(buffer);
        if (raw->header.dwType != RIM_TYPEMOUSE) break;

        USHORT flags = raw->data.mouse.usButtonFlags;
        // Button 5 is the "forward" side button (XBUTTON2). Button 4 (back)
        // is intentionally ignored.
        if (flags & RI_MOUSE_BUTTON_5_DOWN) {
            g_down = true;
            g_fired = false;
            KillTimer(hwnd, TIMER_HOLD);
            SetTimer(hwnd, TIMER_HOLD, g_hold_ms, NULL);
        }
        if (flags & RI_MOUSE_BUTTON_5_UP) {
            g_down = false;
            g_fired = false;
            KillTimer(hwnd, TIMER_HOLD);
        }
        break;
    }
    case WM_TIMER:
        if (wParam == TIMER_HOLD) {
            KillTimer(hwnd, TIMER_HOLD);
            if (g_down && !g_fired) {
                fire_long_press();
            }
        } else if (wParam == TIMER_PARENT) {
            if (g_parent && WaitForSingleObject(g_parent, 0) == WAIT_OBJECT_0) {
                DestroyWindow(hwnd);
            }
        }
        return 0;
    case WM_DESTROY:
        KillTimer(hwnd, TIMER_HOLD);
        KillTimer(hwnd, TIMER_PARENT);
        PostQuitMessage(0);
        return 0;
    default:
        break;
    }
    return DefWindowProcW(hwnd, msg, wParam, lParam);
}

int main(int argc, char** argv) {
    if (argc >= 2) {
        int v = atoi(argv[1]);
        if (v >= 100 && v <= 5000) g_hold_ms = (DWORD)v;
    }

    if (argc >= 3) {
        DWORD parent_pid = (DWORD)strtoul(argv[2], NULL, 10);
        if (parent_pid) {
            g_parent = OpenProcess(SYNCHRONIZE, FALSE, parent_pid);
            if (!g_parent) {
                char err[80];
                _snprintf(err, sizeof(err) - 1, "PARENT_OPEN_FAILED %lu\n", GetLastError());
                err[sizeof(err) - 1] = '\0';
                write_out(err);
                return 2;
            }
        }
    }

    HINSTANCE hInst = GetModuleHandleW(NULL);
    WNDCLASSW wc;
    ZeroMemory(&wc, sizeof(wc));
    wc.lpfnWndProc = WndProc;
    wc.hInstance = hInst;
    wc.lpszClassName = L"ArgosMouseRawInput";
    if (!RegisterClassW(&wc)) {
        char err[80];
        _snprintf(err, sizeof(err) - 1, "WINDOW_FAILED %lu\n", GetLastError());
        err[sizeof(err) - 1] = '\0';
        write_out(err);
        if (g_parent) CloseHandle(g_parent);
        return 1;
    }

    // Hidden top-level window; never shown, never activated, never blocks input.
    g_hwnd = CreateWindowExW(0, wc.lpszClassName, L"ArgosMouseRawInput",
                             WS_OVERLAPPED, 0, 0, 0, 0,
                             NULL, NULL, hInst, NULL);
    if (!g_hwnd) {
        char err[80];
        _snprintf(err, sizeof(err) - 1, "WINDOW_FAILED %lu\n", GetLastError());
        err[sizeof(err) - 1] = '\0';
        write_out(err);
        if (g_parent) CloseHandle(g_parent);
        return 1;
    }

    RAWINPUTDEVICE rid;
    ZeroMemory(&rid, sizeof(rid));
    rid.usUsagePage = 0x01;  // Generic Desktop Controls
    rid.usUsage = 0x02;      // Mouse
    rid.dwFlags = RIDEV_INPUTSINK;  // receive even when not foreground
    rid.hwndTarget = g_hwnd;
    if (!RegisterRawInputDevices(&rid, 1, sizeof(rid))) {
        char err[80];
        _snprintf(err, sizeof(err) - 1, "RAWINPUT_FAILED %lu\n", GetLastError());
        err[sizeof(err) - 1] = '\0';
        write_out(err);
        DestroyWindow(g_hwnd);
        if (g_parent) CloseHandle(g_parent);
        return 1;
    }

    if (g_parent) {
        SetTimer(g_hwnd, TIMER_PARENT, 300, NULL);
    }
    write_out("READY\n");

    MSG msg;
    while (GetMessageW(&msg, NULL, 0, 0) > 0) {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }

    if (g_parent) CloseHandle(g_parent);
    return 0;
}