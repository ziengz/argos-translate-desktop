"""Offline text-to-speech.

Primary engine: Piper neural TTS (local ONNX voices), which synthesizes the
whole utterance to a WAV file first and then plays it, so the beginning of a
sentence can never be clipped by audio-device startup.
Fallback engine: Windows SAPI (pywin32) when a Piper voice is not installed.

All synthesis and playback happen on one daemon worker thread, so the Qt GUI
thread is never blocked.
"""

import os
import queue
import sys
import tempfile
import threading
import time
import wave
from pathlib import Path

try:
    import pythoncom
    import win32com.client
except Exception:  # pragma: no cover - pywin32 missing
    pythoncom = None
    win32com = None

try:
    import winsound
except Exception:  # pragma: no cover - non-Windows
    winsound = None

# SVSFlagsAsync | SVSFPurgeBeforeSpeak
_SPEAK_FLAGS = 1 | 2

# Piper voice files.  Only Chinese and English voices are bundled by default.
_PIPER_VOICES = {
    "en": "en_US-lessac-medium.onnx",
    "zh": "zh_CN-huayan-medium.onnx",
    "zt": "zh_CN-huayan-medium.onnx",
}
# Slightly slower than default for clearer pronunciation.
_PIPER_LENGTH_SCALE = 1.12
_PIPER_VOLUME = 0.9
_LEAD_SILENCE_SEC = 0.22
_TAIL_SILENCE_SEC = 0.05

# Keywords used to match installed SAPI voices for a language code.
_VOICE_KEYWORDS = {
    "zh": ("chinese", "huihui", "kangkang", "yaoyao"),
    "en": ("english", "zira", "david", "mark"),
    "ja": ("japanese", "haruka", "ayumi", "ichiro", "sayaka"),
    "ko": ("korean", "heami"),
    "fr": ("french", "hortense", "julie", "paul"),
    "de": ("german", "hedda", "katja", "stefan"),
    "es": ("spanish", "helena", "laura", "pablo"),
    "ru": ("russian", "irina", "pavel"),
}


def _normalize_code(lang_code):
    return (lang_code or "").split("-")[0].split("_")[0].lower()


def _find_piper_voice_dir():
    """Locate the folder containing Piper .onnx voices."""
    env_dir = os.environ.get("ARGOS_PIPER_VOICES")
    if env_dir:
        p = Path(env_dir)
        if p.is_dir():
            return p
    # PyInstaller exe: look next to the exe first (release layout), then in
    # the bundled _MEIPASS directory if voices were embedded.
    try:
        candidates = [Path(sys.executable).resolve().parent / "models" / "piper_voices"]
    except Exception:
        candidates = []
    meipass = getattr(sys, "_MEIPASS", None)
    if meipass:
        candidates.append(Path(meipass) / "models" / "piper_voices")
    for candidate in candidates:
        if candidate.is_dir():
            return candidate
    # Source checkout: walk up to find models/piper_voices.
    here = Path(__file__).resolve()
    for parent in here.parents:
        candidate = parent / "models" / "piper_voices"
        if candidate.is_dir():
            return candidate
    return Path.home() / ".local" / "share" / "argos-translate" / "piper_voices"


class SpeechEngine:
    """Non-blocking TTS wrapper: Piper first, SAPI fallback."""

    def __init__(self):
        self._queue = queue.Queue()
        self._thread = None
        self._lock = threading.Lock()
        self._available = None
        self._stop_playback_requested = threading.Event()
        self._voice_dir = _find_piper_voice_dir()
        cache_dir = Path.home() / ".argos-translate" / "tts"
        try:
            cache_dir.mkdir(parents=True, exist_ok=True)
        except Exception:
            cache_dir = Path(tempfile.gettempdir()) / "ArgosTranslateTTS"
            cache_dir.mkdir(parents=True, exist_ok=True)
        self._wav_path = cache_dir / "speech.wav"

    # ------------------------------------------------------------------
    def start(self):
        """Start the worker early so module imports do not delay first use."""
        self._ensure_worker()

    def _ensure_worker(self):
        with self._lock:
            if self._thread is not None and self._thread.is_alive():
                return
            self._stop_playback_requested.clear()
            self._thread = threading.Thread(
                target=self._worker, name="argos-speech", daemon=True
            )
            self._thread.start()

    # ------------------------------------------------------------------
    def _worker(self):
        # Import Piper on the worker thread (lazy, non-blocking for the GUI).
        piper_voice_cls = None
        syn_config_cls = None
        try:
            from piper_tts import PiperVoice, SynthesisConfig

            piper_voice_cls = PiperVoice
            syn_config_cls = SynthesisConfig
        except Exception:
            piper_voice_cls = None
            syn_config_cls = None

        self._piper_voice_cls = piper_voice_cls
        self._syn_config_cls = syn_config_cls
        self._piper_cache = {}
        self._sapi_state = None
        self._available = piper_voice_cls is not None or (
            pythoncom is not None and win32com is not None
        )

        while True:
            item = self._queue.get()
            if item is None:
                break
            # Keep only the newest request if the user clicked several times.
            stop_requested = False
            while True:
                try:
                    newer = self._queue.get_nowait()
                except queue.Empty:
                    break
                if newer is None:
                    stop_requested = True
                    break
                item = newer
            if stop_requested:
                break
            text, lang_code = item
            if self._speak_piper(text, lang_code):
                continue
            self._speak_sapi(text, lang_code)

    # ------------------------------------------------------------------
    def _select_piper_model_name(self, text, lang_code):
        code = _normalize_code(lang_code)
        name = _PIPER_VOICES.get(code)
        if name:
            return name
        # Unknown/unsupported language tag: use script heuristics.
        if any("\u4e00" <= ch <= "\u9fff" for ch in text):
            return _PIPER_VOICES["zh"]
        if any(ch.isalpha() for ch in text):
            return _PIPER_VOICES["en"]
        return None

    def _load_piper_voice(self, model_name):
        voice = self._piper_cache.get(model_name)
        if voice is not None:
            return voice
        if self._piper_voice_cls is None:
            return None
        model_path = self._voice_dir / model_name
        if not model_path.is_file():
            return None
        # Keep one voice cached to limit memory usage.
        self._piper_cache.clear()
        voice = self._piper_voice_cls.load(str(model_path))
        self._piper_cache[model_name] = voice
        return voice

    def _speak_piper(self, text, lang_code):
        if self._piper_voice_cls is None or self._syn_config_cls is None:
            return False
        if winsound is None:
            return False
        model_name = self._select_piper_model_name(text, lang_code)
        if not model_name:
            return False
        try:
            voice = self._load_piper_voice(model_name)
            if voice is None:
                return False
            config = self._syn_config_cls(
                length_scale=_PIPER_LENGTH_SCALE, volume=_PIPER_VOLUME
            )
            chunks = list(voice.synthesize(text, syn_config=config))
            if not chunks:
                return False
            first = chunks[0]
            sample_rate = first.sample_rate
            sample_width = first.sample_width
            channels = first.sample_channels
            pcm = b"".join(c.audio_int16_bytes for c in chunks)
            frame_bytes = max(1, sample_width * channels)
            lead = b"\x00" * (int(sample_rate * _LEAD_SILENCE_SEC) * frame_bytes)
            tail = b"\x00" * (int(sample_rate * _TAIL_SILENCE_SEC) * frame_bytes)

            # Stop any previous playback before overwriting the WAV file.
            try:
                winsound.PlaySound(None, 0)
            except Exception:
                pass
            time.sleep(0.02)
            with wave.open(str(self._wav_path), "wb") as wav_file:
                wav_file.setnchannels(channels)
                wav_file.setsampwidth(sample_width)
                wav_file.setframerate(sample_rate)
                wav_file.writeframes(lead + pcm + tail)
            if self._stop_playback_requested.is_set():
                return True
            winsound.PlaySound(
                str(self._wav_path),
                winsound.SND_FILENAME
                | winsound.SND_ASYNC
                | winsound.SND_NODEFAULT,
            )
            return True
        except Exception:
            return False

    # ------------------------------------------------------------------
    def _init_sapi(self):
        if self._sapi_state is not None:
            return self._sapi_state
        if pythoncom is None or win32com is None:
            self._sapi_state = (None, [])
            return self._sapi_state
        voice = None
        voices = []
        try:
            pythoncom.CoInitialize()
        except Exception:
            pass
        try:
            voice = win32com.client.Dispatch("SAPI.SpVoice")
            tokens = voice.GetVoices()
            for i in range(tokens.Count):
                token = tokens.Item(i)
                try:
                    desc = token.GetDescription()
                except Exception:
                    desc = ""
                voices.append((desc, desc.lower(), token))
            # Slower fallback rate and audible prewarm to open the audio stream.
            try:
                voice.Rate = -2
            except Exception:
                pass
            if voices:
                try:
                    voice.Speak(" ", _SPEAK_FLAGS)
                    time.sleep(0.35)
                    voice.Speak("", _SPEAK_FLAGS)
                except Exception:
                    pass
        except Exception:
            voice = None
            voices = []
        self._sapi_state = (voice, voices)
        return self._sapi_state

    def _speak_sapi(self, text, lang_code):
        if pythoncom is None or win32com is None:
            return
        voice, voices = self._init_sapi()
        if voice is None:
            return
        try:
            code = _normalize_code(lang_code)
            keywords = _VOICE_KEYWORDS.get(code, ())
            for _desc, lower_desc, token in voices:
                if any(k in lower_desc for k in keywords):
                    voice.Voice = token
                    break
            voice.Speak(text, _SPEAK_FLAGS)
        except Exception:
            pass

    # ------------------------------------------------------------------
    @property
    def available(self):
        piper_ok = False
        try:
            any_voice = any(
                (self._voice_dir / name).is_file()
                for name in set(_PIPER_VOICES.values())
            )
            if any_voice:
                piper_ok = True
        except Exception:
            pass
        if piper_ok:
            return True
        return self._available is not False and (
            pythoncom is not None and win32com is not None
        )

    def speak(self, text, lang_code=None):
        """Queue text for asynchronous speech. Returns immediately."""
        text = (text or "").strip()
        if not text or winsound is None:
            return False
        if len(text) > 1200:
            text = text[:1200]
        if not self.available:
            return False
        self._stop_playback_requested.clear()
        self._ensure_worker()
        self._queue.put((text, lang_code))
        return True

    def stop(self):
        self._stop_playback_requested.set()
        try:
            if winsound is not None:
                winsound.PlaySound(None, 0)
        except Exception:
            pass
        try:
            self._queue.put(None)
        except Exception:
            pass