import json
import os
import sys

# Argos Translate local worker: one JSON request per line, one JSON response per line.
def emit(obj):
    sys.stdout.write(json.dumps(obj, ensure_ascii=False) + "\n")
    sys.stdout.flush()

try:
    from argostranslate import translate as argos_translate
except Exception as exc:
    emit({"id": 0, "ok": False, "error": "argostranslate import failed: %s" % exc})
    sys.exit(1)

_translations = {}

for raw in sys.stdin:
    raw = raw.strip()
    if not raw:
        continue
    req_id = 0
    try:
        req = json.loads(raw)
        req_id = req.get("id", 0)
        text = req.get("text", "")
        from_code = req.get("from", "")
        to_code = req.get("to", "")
        if not text.strip():
            emit({"id": req_id, "ok": True, "text": "", "req_text": text, "from": from_code, "to": to_code})
            continue
        key = (from_code, to_code)
        trans = _translations.get(key)
        if trans is None:
            trans = argos_translate.get_translation_from_codes(from_code, to_code)
            if trans is not None:
                _translations[key] = trans
        if trans is None:
            emit({"id": req_id, "ok": False, "error": "missing_package", "from": from_code, "to": to_code, "req_text": text})
        else:
            out = trans.translate(text)
            emit({"id": req_id, "ok": True, "text": out, "req_text": text, "from": from_code, "to": to_code})
    except Exception as exc:
        emit({"id": req_id, "ok": False, "error": str(exc)})