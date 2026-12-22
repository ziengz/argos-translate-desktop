"""Online dictionary lookup (Youdao public dictionary JSON API) with cache."""

import re
import threading

import requests

DICT_URL = "https://dict.youdao.com/jsonapi"
HEADERS = {
    "User-Agent": (
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 "
        "(KHTML, like Gecko) Chrome/120.0 Safari/537.36"
    )
}
MEANING_LIMIT = 160

_cache = {}
_cache_lock = threading.Lock()


def _clean(text):
    if not text:
        return ""
    return re.sub(r"\s+", " ", str(text)).strip()


def _truncate(text, limit=MEANING_LIMIT):
    text = _clean(text)
    if len(text) > limit:
        return text[:limit].rstrip("；;，, ") + "…"
    return text


def _parse_ec(data, query):
    """Parse English -> Chinese dictionary entries."""
    ec = data.get("ec") or {}
    words = ec.get("word") or []
    if not words:
        return None
    w = words[0]
    entries = []
    for trs in w.get("trs") or []:
        for tr in trs.get("tr") or []:
            value = (tr.get("l") or {}).get("i")
            if isinstance(value, list):
                text = "".join(
                    part if isinstance(part, str) else part.get("#text", "")
                    for part in value
                )
            else:
                text = str(value or "")
            text = _clean(text)
            if not text:
                continue
            match = re.match(r"^([a-zA-Z]{1,8}\.\s*)(.*)$", text)
            if match:
                pos, meaning = match.group(1).strip(), match.group(2)
            else:
                pos, meaning = "", text
            entries.append(
                {"word": query, "pos": pos, "meaning": _truncate(meaning)}
            )
    return {
        "query": query,
        "kind": "en",
        "headword": query,
        "phonetic_us": _clean(w.get("usphone")),
        "phonetic_uk": _clean(w.get("ukphone")),
        "entries": entries,
        "error": False,
    }


def _parse_ce(data, query):
    """Parse Chinese -> English dictionary entries."""
    ce = data.get("ce") or {}
    words = ce.get("word") or []
    entries = []
    for w in words:
        for trs in w.get("trs") or []:
            for tr in trs.get("tr") or []:
                l = tr.get("l") or {}
                pos = _clean(l.get("pos"))
                word_text = ""
                value = l.get("i")
                if isinstance(value, list):
                    for part in value:
                        if isinstance(part, dict) and part.get("#text"):
                            word_text = _clean(part.get("#text"))
                            break
                        if isinstance(part, str) and part.strip():
                            word_text = _clean(part)
                            break
                meaning = _clean(l.get("#tran"))
                if not meaning and isinstance(value, list):
                    meaning = _clean(
                        "".join(p for p in value if isinstance(p, str))
                    )
                meaning = meaning.rstrip("；; ")
                if not word_text and not meaning:
                    continue
                entries.append(
                    {
                        "word": word_text or query,
                        "pos": pos,
                        "meaning": _truncate(meaning),
                    }
                )
    if not entries:
        return None
    return {
        "query": query,
        "kind": "zh",
        "headword": query,
        "phonetic_us": "",
        "phonetic_uk": "",
        "entries": entries,
        "error": False,
    }


def _parse_response(data, query):
    result = _parse_ec(data, query)
    if result and result["entries"]:
        return result
    result = _parse_ce(data, query)
    if result and result["entries"]:
        return result
    return {
        "query": query,
        "kind": "",
        "headword": query,
        "phonetic_us": "",
        "phonetic_uk": "",
        "entries": [],
        "error": False,
    }


def lookup_dictionary(query):
    """Look up a word/phrase and return a dict result. Never raises."""
    query = (query or "").strip()
    if not query:
        return {
            "query": query,
            "kind": "",
            "headword": query,
            "phonetic_us": "",
            "phonetic_uk": "",
            "entries": [],
            "error": False,
        }
    key = query.lower() if query.isascii() else query
    with _cache_lock:
        cached = _cache.get(key)
    if cached is not None:
        return cached

    try:
        resp = requests.get(
            DICT_URL, params={"q": query}, headers=HEADERS, timeout=6
        )
        resp.raise_for_status()
        result = _parse_response(resp.json(), query)
    except Exception:
        result = {
            "query": query,
            "kind": "",
            "headword": query,
            "phonetic_us": "",
            "phonetic_uk": "",
            "entries": [],
            "error": True,
        }

    # Only cache successful (including truly-empty) results, not transient errors
    if not result.get("error"):
        with _cache_lock:
            if len(_cache) > 300:
                _cache.clear()
            _cache[key] = result
    return result