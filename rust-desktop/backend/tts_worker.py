import os
import sys
import wave
from pathlib import Path

# Usage: tts_worker.py <text> <lang_code> <output.wav>
PIPER_LENGTH_SCALE = 1.12
PIPER_VOLUME = 0.9
LEAD_SILENCE_SEC = 0.22
TAIL_SILENCE_SEC = 0.05

def voices_dir():
    env = os.environ.get("ARGOS_PIPER_VOICES")
    candidates = []
    if env:
        candidates.append(Path(env))
    candidates += [
        Path(__file__).resolve().parent.parent / "models" / "piper_voices",
        Path(sys.executable).resolve().parent / "models" / "piper_voices",
        Path.cwd() / "models" / "piper_voices",
        Path(r"E:\argos-translate-master\models\piper_voices"),
        Path.home() / ".local" / "share" / "argos-translate" / "piper_voices",
    ]
    for c in candidates:
        if c.is_dir():
            return c
    return None

def main():
    if len(sys.argv) < 4:
        return 2
    text, lang_code, out_path = sys.argv[1], sys.argv[2], sys.argv[3]
    base = (lang_code or "en").split("-")[0].split("_")[0].lower()
    model_name = "zh_CN-huayan-medium.onnx" if base in ("zh", "zt") else "en_US-lessac-medium.onnx"
    vd = voices_dir()
    if vd is None:
        return 3
    model_path = vd / model_name
    if not model_path.is_file():
        return 4
    from piper_tts import PiperVoice, SynthesisConfig
    voice = PiperVoice.load(str(model_path))
    cfg = SynthesisConfig(length_scale=PIPER_LENGTH_SCALE, volume=PIPER_VOLUME)
    chunks = list(voice.synthesize(text, syn_config=cfg))
    if not chunks:
        return 5
    first = chunks[0]
    sr, sw, ch = first.sample_rate, first.sample_width, first.sample_channels
    pcm = b"".join(c.audio_int16_bytes for c in chunks)
    frame = max(1, sw * ch)
    lead = b"\x00" * (int(sr * LEAD_SILENCE_SEC) * frame)
    tail = b"\x00" * (int(sr * TAIL_SILENCE_SEC) * frame)
    Path(out_path).parent.mkdir(parents=True, exist_ok=True)
    with wave.open(out_path, "wb") as wf:
        wf.setnchannels(ch)
        wf.setsampwidth(sw)
        wf.setframerate(sr)
        wf.writeframes(lead + pcm + tail)
    return 0

if __name__ == "__main__":
    sys.exit(main())
