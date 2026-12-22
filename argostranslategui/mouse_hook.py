"""Global mouse trigger: detect long-press of the mouse forward side button.

The trigger runs in a tiny native helper executable that observes the mouse
with Windows Raw Input (RIDEV_INPUTSINK).  Raw Input only *observes* input; it
never installs a low-level hook, so it cannot block, delay or freeze normal
mouse clicks anywhere on the desktop.  Only the forward side button (button 5
/ XBUTTON2) is watched.  The helper reports a long press *as soon as* the
button has been held for the configured time (while it is still down), and
emits ``LONG <x> <y>`` lines on stdout.  A pure-Python polling fallback is used
if the helper binary is missing.
"""

import ctypes
import ctypes.wintypes as wt
import os
import subprocess
import threading
import time
from pathlib import Path

from PyQt5.QtCore import QObject, pyqtSignal

XBUTTON1 = 0x0001
XBUTTON2 = 0x0002
VK_XBUTTON1 = 0x05
VK_XBUTTON2 = 0x06

user32 = ctypes.WinDLL("user32", use_last_error=True)


class _POINT(ctypes.Structure):
    _fields_ = [("x", wt.LONG), ("y", wt.LONG)]


class GlobalMouseHook(QObject):
    """Emits ``long_pressed(global_x, global_y)`` on a long forward-button hold."""

    long_pressed = pyqtSignal(int, int)
    helper_failed = pyqtSignal(str)

    def __init__(self, hold_seconds=0.5, button=XBUTTON2, parent=None):
        super().__init__(parent)
        self.hold_seconds = hold_seconds
        # Only the forward side button is supported (the helper observes
        # Raw Input button 5 / XBUTTON2 exclusively).
        self.button = XBUTTON2
        self._proc = None
        self._stdout_thread = None
        self._stderr_thread = None
        self._stop_event = threading.Event()
        self._started = False
        self._lock = threading.Lock()
        self._helper_ready = threading.Event()

    # ------------------------------------------------------------------
    @staticmethod
    def _helper_path():
        base = Path(__file__).resolve().parent / "bin"
        return base / "argos_mouse_hook.exe"

    @staticmethod
    def parse_helper_line(line):
        """Return (x, y) for a ``LONG x y`` helper line, else None."""
        parts = (line or "").strip().split()
        if len(parts) == 3 and parts[0] == "LONG":
            try:
                return int(parts[1]), int(parts[2])
            except ValueError:
                return None
        return None

    # ------------------------------------------------------------------
    def start(self):
        with self._lock:
            if self._started:
                return
            self._started = True
            self._stop_event.clear()
        helper = self._helper_path()
        if helper.exists():
            try:
                self._start_helper(helper)
                return
            except Exception as exc:  # pragma: no cover - defensive
                self._terminate_proc()
                self.helper_failed.emit(f"helper start failed: {exc}")
        # Fallback: polling GetAsyncKeyState on a background thread.
        self._stdout_thread = threading.Thread(
            target=self._run_polling, name="argos-mouse-poll", daemon=True
        )
        self._stdout_thread.start()

    def _start_helper(self, helper):
        creationflags = getattr(subprocess, "CREATE_NO_WINDOW", 0)
        hold_ms = str(max(100, int(self.hold_seconds * 1000)))
        self._helper_ready.clear()
        self._proc = subprocess.Popen(
            [str(helper), hold_ms, str(os.getpid())],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            stdin=subprocess.DEVNULL,
            text=True,
            encoding="utf-8",
            errors="replace",
            bufsize=1,
            creationflags=creationflags,
        )
        self._stdout_thread = threading.Thread(
            target=self._read_stdout,
            args=(self._proc,),
            name="argos-mouse-stdout",
            daemon=True,
        )
        self._stderr_thread = threading.Thread(
            target=self._read_stderr,
            args=(self._proc,),
            name="argos-mouse-stderr",
            daemon=True,
        )
        self._stdout_thread.start()
        self._stderr_thread.start()
        # Give the helper a moment to confirm hook installation; if it died
        # immediately (e.g. parent handle could not be opened), fall back.
        self._helper_ready.wait(0.8)
        if self._proc is not None and self._proc.poll() is not None:
            raise RuntimeError("mouse hook helper exited during startup")

    def _read_stdout(self, proc):
        try:
            for raw in iter(proc.stdout.readline, ""):
                if self._stop_event.is_set():
                    break
                line = raw.strip()
                if not line:
                    continue
                if line == "READY":
                    self._helper_ready.set()
                    continue
                parsed = self.parse_helper_line(line)
                if parsed is not None:
                    self.long_pressed.emit(parsed[0], parsed[1])
        except Exception:
            pass

    def _read_stderr(self, proc):
        try:
            text = proc.stderr.read().strip()
            if text and not self._stop_event.is_set():
                self.helper_failed.emit(text)
        except Exception:
            pass

    def _run_polling(self):
        """Fallback without Raw Input: poll only the forward side button."""
        down_at = None
        fired = False
        while not self._stop_event.is_set():
            try:
                pressed = bool(user32.GetAsyncKeyState(VK_XBUTTON2) & 0x8000)
            except Exception:
                pressed = False
            if pressed:
                if down_at is None:
                    down_at = time.monotonic()
                    fired = False
                if not fired and time.monotonic() - down_at >= self.hold_seconds:
                    fired = True
                    pt = _POINT()
                    if user32.GetCursorPos(ctypes.byref(pt)):
                        self.long_pressed.emit(int(pt.x), int(pt.y))
            elif down_at is not None:
                # Released before the threshold: a normal forward click.
                down_at = None
                fired = False
            self._stop_event.wait(0.02)

    # ------------------------------------------------------------------
    def _terminate_proc(self):
        proc = self._proc
        self._proc = None
        if proc is None:
            return
        try:
            if proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(timeout=1.0)
                except Exception:
                    proc.kill()
        except Exception:
            pass
        for stream in (proc.stdout, proc.stderr):
            try:
                if stream is not None:
                    stream.close()
            except Exception:
                pass

    def stop(self):
        with self._lock:
            if not self._started:
                return
            self._started = False
            self._stop_event.set()
        self._terminate_proc()