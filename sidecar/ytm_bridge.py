import concurrent.futures
import functools
import json
import os
import random
import re
import shlex
import shutil
import sys
import threading
import time
import urllib.request
from pathlib import Path
from typing import Any

import yt_dlp
import ytmusicapi
from ytmusicapi import OAuthCredentials, YTMusic

CONFIG_DIR = Path(
    os.environ.get("RESONA_CONFIG_DIR")
    or (Path.home() / ".resona")
)
CONFIG_DIR.mkdir(parents=True, exist_ok=True)
BROWSER_AUTH_PATH = CONFIG_DIR / "browser.json"
OAUTH_AUTH_PATH = CONFIG_DIR / "oauth.json"
OAUTH_CREDS_PATH = CONFIG_DIR / "oauth_client.json"

_yt_lock = threading.RLock()
_stdout_lock = threading.Lock()
_rpc_out = sys.stdout
_fetch_locks_guard = threading.Lock()
_fetch_locks: dict[str, threading.Lock] = {}
_active_seq_lock = threading.Lock()
_active_seq = 0
_yt_instance: YTMusic | None = None
_auth_mode = "guest"
_pending_oauth: dict[str, Any] = {}

_GOOGLE_SIZE_RE = re.compile(r"=(?:w\d+-h\d+|s\d+)[^/?#]*")
_YTIMG_RE = re.compile(r"https?://i\d?\.ytimg\.com/vi/([^/]+)/(?:default|mqdefault|hqdefault)\.jpg")


@functools.lru_cache(maxsize=1)
def _find_node_path() -> str | None:
    found = shutil.which("node")
    if found:
        return found
    for candidate in (
        Path(r"C:\Program Files\nodejs\node.exe"),
        Path(r"C:\Program Files (x86)\nodejs\node.exe"),
    ):
        if candidate.exists():
            return str(candidate)
    return None


@functools.lru_cache(maxsize=2048)
def _resolve_ytimg_hd(vid_id: str, fallback_url: str) -> str:
    for variant in ("maxresdefault.jpg", "sddefault.jpg"):
        candidate = f"https://i.ytimg.com/vi/{vid_id}/{variant}"
        try:
            req = urllib.request.Request(
                candidate,
                method="HEAD",
                headers={"User-Agent": "Mozilla/5.0"},
            )
            with urllib.request.urlopen(req, timeout=1.2) as resp:
                clen = int(resp.headers.get("Content-Length") or "0")
                if resp.status == 200 and clen > 4000:
                    return candidate
        except Exception:
            continue
    return fallback_url


def upgrade_thumb_url(url: str, upgrade_size: int | None = None) -> str:
    size = upgrade_size or 420
    if "googleusercontent.com" in url or "yt3.ggpht.com" in url:
        if _GOOGLE_SIZE_RE.search(url):
            return _GOOGLE_SIZE_RE.sub(f"=w{size}-h{size}-l90-rj", url, count=1)
        if "=" not in url.rsplit("/", 1)[-1]:
            return f"{url}=w{size}-h{size}-l90-rj"
        return url
    return url


def _load_saved_oauth_creds() -> tuple[str, str] | None:
    if OAUTH_CREDS_PATH.exists():
        try:
            creds_raw = json.loads(OAUTH_CREDS_PATH.read_text(encoding="utf-8"))
            cid = str(creds_raw.get("client_id") or "").strip()
            csec = str(creds_raw.get("client_secret") or "").strip()
            if cid and csec:
                return cid, csec
        except Exception:
            pass
    env_id = os.environ.get("RESONA_OAUTH_CLIENT_ID", "").strip()
    env_sec = os.environ.get("RESONA_OAUTH_CLIENT_SECRET", "").strip()
    if env_id and env_sec:
        return env_id, env_sec
    return None


def _create_yt() -> tuple[YTMusic, str]:
    saved_creds = _load_saved_oauth_creds()
    if OAUTH_AUTH_PATH.exists() and saved_creds is not None:
        try:
            cid, csec = saved_creds
            creds = OAuthCredentials(client_id=cid, client_secret=csec)
            return YTMusic(str(OAUTH_AUTH_PATH), oauth_credentials=creds), "oauth"
        except Exception:
            pass
    if BROWSER_AUTH_PATH.exists():
        try:
            return YTMusic(str(BROWSER_AUTH_PATH)), "browser"
        except Exception:
            pass
    return YTMusic(), "guest"


def get_yt() -> tuple[YTMusic, str]:
    global _yt_instance, _auth_mode
    with _yt_lock:
        if _yt_instance is None:
            _yt_instance, _auth_mode = _create_yt()
        return _yt_instance, _auth_mode


def reload_yt() -> tuple[YTMusic, str]:
    global _yt_instance, _auth_mode
    with _yt_lock:
        _yt_instance, _auth_mode = _create_yt()
        return _yt_instance, _auth_mode


def best_thumb(thumbs: Any, upgrade_size: int | None = None) -> str | None:
    if not isinstance(thumbs, list) or not thumbs:
        return None
    best = max(
        (t for t in thumbs if isinstance(t, dict) and t.get("url")),
        key=lambda t: (t.get("width") or 0) * (t.get("height") or 0),
        default=None,
    )
    if not best:
        return None
    return upgrade_thumb_url(str(best["url"]), upgrade_size)


_STATS_RE = re.compile(
    r"(?i)(?:[•·]\s*)?\b[\d.,]+\s*[KMBT]?\s*(?:plays?|views?|monthly\s+(?:listeners?|audience)|listeners?|audience|subscribers?|watching)\b"
)
_SAFE_VIDEO_ID_RE = re.compile(r"^[A-Za-z0-9_-]{4,64}$")


def _is_valid_video_id(video_id: str) -> bool:
    return bool(_SAFE_VIDEO_ID_RE.fullmatch(video_id))


def _is_safe_https_url(url: str) -> bool:
    s = (url or "").strip()
    if not s.startswith("https://") or "\r" in s or "\n" in s or " " in s or "\\" in s:
        return False
    host = s[len("https://") :].split("/", 1)[0].split("?", 1)[0].split("#", 1)[0]
    return bool(host)


def _strip_stats_text(text: str) -> str:
    cleaned = _STATS_RE.sub("", text)
    parts = [p.strip() for p in re.split(r"[•·]", cleaned)]
    parts = [
        p
        for p in parts
        if p and not re.search(r"(?i)\b(plays?|views?|listeners?|audience|subscribers?)\b", p)
    ]
    return " · ".join(parts).strip(" ,·•")


def norm_artists(raw: Any) -> list[dict[str, Any]]:
    if not isinstance(raw, list):
        return []
    out = []
    for a in raw:
        if isinstance(a, dict) and a.get("name"):
            name = _strip_stats_text(str(a["name"]))
            if name:
                out.append({"name": name, "id": a.get("id")})
        elif isinstance(a, str) and a:
            name = _strip_stats_text(a)
            if name:
                out.append({"name": name, "id": None})
    return out


def norm_album_ref(raw: Any) -> dict[str, Any] | None:
    if isinstance(raw, dict) and raw.get("name"):
        return {"name": str(raw["name"]), "id": raw.get("id")}
    return None


def _parse_duration_seconds(raw_val: Any, text_val: Any) -> int | None:
    if isinstance(raw_val, (int, float)) and raw_val > 0:
        return int(raw_val)
    if not isinstance(text_val, str) or not text_val.strip():
        return None
    parts = [p.strip() for p in text_val.strip().split(":")]
    if not all(p.isdigit() for p in parts):
        return None
    secs = 0
    for p in parts:
        secs = secs * 60 + int(p)
    return secs if secs > 0 else None


_NOISE_SUFFIX_RE = re.compile(
    r"(?i)\s*[\(\[]\s*(?:official\s*(?:music\s*)?(?:video|audio|lyric\s*video|lyrics|visualizer|hd|4k)|lyric(?:s|\s*video)?|audio|full\s*(?:song|video|audio)|explicit|hd|4k|hq|mv|music\s*video|video\s*song|with\s*lyrics)\s*[\)\]]"
)
_CLEAN_EDIT_RE = re.compile(r"(?i)[\(\[]\s*(?:clean|radio\s*edit|edited)\s*[\)\]]|\bclean\s+version\b")


def _is_clean_edit_title(title: str) -> bool:
    return bool(_CLEAN_EDIT_RE.search(title or ""))


def _canonical_track_key(title: str, artists: list[dict[str, Any]]) -> str:
    norm_title = (title or "").lower()
    while True:
        stripped = _NOISE_SUFFIX_RE.sub(" ", norm_title)
        if stripped == norm_title:
            break
        norm_title = stripped
    norm_title = re.sub(r"\b(?:feat\.?|ft\.?)\s+[^(\[]+", " ", norm_title)
    norm_title = re.sub(r"[^\w\s]+", " ", norm_title, flags=re.UNICODE)
    norm_title = re.sub(r"\s+", " ", norm_title).strip()
    first_artist = ""
    if artists and isinstance(artists[0], dict):
        first_artist = str(artists[0].get("name") or "").lower()
    first_artist = re.sub(r"[^\w\s]+", " ", first_artist, flags=re.UNICODE)
    first_artist = " ".join(first_artist.split()[:2])
    return f"{norm_title}|{first_artist}"


def _has_explicit_flag(raw: dict[str, Any]) -> bool:
    if bool(raw.get("isExplicit", False)):
        return True
    badges = raw.get("badges")
    if isinstance(badges, list):
        for b in badges:
            if isinstance(b, dict) and "explicit" in json.dumps(b).lower():
                return True
    return False


def norm_track(raw: dict[str, Any], default_album: dict[str, Any] | None = None) -> dict[str, Any] | None:
    video_id = raw.get("videoId")
    if not video_id:
        return None
    album = norm_album_ref(raw.get("album")) or default_album
    dur_text = raw.get("duration")
    dur_secs = _parse_duration_seconds(raw.get("duration_seconds"), dur_text)
    return {
        "video_id": str(video_id),
        "title": str(raw.get("title") or "Untitled Track"),
        "artists": norm_artists(raw.get("artists")),
        "album": album,
        "duration": dur_text,
        "duration_seconds": dur_secs,
        "thumbnail_url": best_thumb(raw.get("thumbnails") or raw.get("thumbnail"), 360),
        "is_explicit": _has_explicit_flag(raw),
        "like_status": raw.get("likeStatus"),
        "set_video_id": raw.get("setVideoId"),
        "playlist_id": raw.get("playlistId"),
        "plays": None,
        "result_type": str(raw.get("resultType") or raw.get("videoType") or "song"),
    }


def norm_card(raw: dict[str, Any]) -> dict[str, Any] | None:
    if not isinstance(raw, dict):
        return None
    rt = str(raw.get("resultType") or "").lower()
    browse_id = raw.get("browseId")
    playlist_id = raw.get("playlistId")
    video_id = raw.get("videoId")

    if not rt:
        if video_id:
            rt = "song"
        elif playlist_id or (isinstance(browse_id, str) and browse_id.startswith(("VL", "PL", "RD"))):
            rt = "playlist"
        elif isinstance(browse_id, str) and browse_id.startswith("MPREb"):
            rt = "album"
        elif isinstance(browse_id, str) and browse_id.startswith("UC"):
            rt = "artist"
        elif isinstance(browse_id, str) and browse_id.startswith("MPSP"):
            rt = "podcast"
        elif raw.get("year") and browse_id:
            rt = "album"
        elif browse_id:
            rt = "album"

    title = raw.get("title") or raw.get("artist") or raw.get("name")
    if not title and raw.get("artists"):
        names = [a.get("name") for a in raw["artists"] if isinstance(a, dict) and a.get("name")]
        title = ", ".join(names)
    if not title:
        return None

    subtitle_parts = []
    if raw.get("type"):
        subtitle_parts.append(str(raw["type"]))
    if raw.get("year"):
        subtitle_parts.append(str(raw["year"]))
    artists = norm_artists(raw.get("artists"))
    if artists and rt != "artist":
        subtitle_parts.append(", ".join(a["name"] for a in artists))
    elif raw.get("author"):
        author = raw["author"]
        if isinstance(author, dict):
            author = author.get("name")
        if author:
            if str(author).strip().lower() in ("youtube music", "youtube"):
                author = "Resona Editorial"
            subtitle_parts.append(str(author))
    elif raw.get("description"):
        desc_clean = _strip_stats_text(str(raw["description"])[:80])
        if desc_clean:
            subtitle_parts.append(desc_clean)

    item_id = str(browse_id or playlist_id or video_id or title)
    if not browse_id and rt == "artist" and artists and artists[0].get("id"):
        browse_id = artists[0]["id"]
        item_id = str(browse_id)

    return {
        "kind": rt or "item",
        "id": item_id,
        "title": str(title),
        "subtitle": " · ".join(p for p in subtitle_parts if p),
        "thumbnail_url": best_thumb(raw.get("thumbnails") or raw.get("thumbnail"), 420),
        "browse_id": browse_id,
        "video_id": video_id,
        "playlist_id": playlist_id,
        "params": raw.get("params"),
        "is_explicit": bool(raw.get("isExplicit", False)),
        "rank": str(raw["rank"]) if raw.get("rank") is not None else None,
        "trend": raw.get("trend"),
    }


def handle_ping(_params: dict[str, Any]) -> dict[str, Any]:
    return {"ok": True}


def handle_auth_status(_params: dict[str, Any]) -> dict[str, Any]:
    yt, mode = get_yt()
    account_name = None
    channel_handle = None
    avatar_url = None
    authenticated = mode != "guest"
    if authenticated:
        try:
            info = yt.get_account_info()
            account_name = info.get("accountName")
            channel_handle = info.get("channelHandle")
            avatar_url = info.get("accountPhotoUrl")
        except Exception:
            pass
    return {
        "authenticated": authenticated,
        "mode": mode,
        "account_name": account_name,
        "channel_handle": channel_handle,
        "avatar_url": avatar_url,
        "config_dir": str(CONFIG_DIR),
        "ytmusicapi_version": getattr(ytmusicapi, "__version__", "unknown"),
        "ytdlp_version": getattr(yt_dlp.version, "__version__", "unknown"),
        "oauth_configured": bool(
            OAUTH_CREDS_PATH.exists() or os.environ.get("RESONA_OAUTH_CLIENT_ID")
        ),
    }


def _extract_balanced_braces(text: str, open_idx: int) -> str | None:
    depth = 0
    in_str: str | None = None
    escaped = False
    for i in range(open_idx, len(text)):
        ch = text[i]
        if in_str is not None:
            if escaped:
                escaped = False
            elif ch == "\\":
                escaped = True
            elif ch == in_str:
                in_str = None
            continue
        if ch in ('"', "'"):
            in_str = ch
        elif ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                return text[open_idx : i + 1]
    return None


def _normalize_browser_headers(raw: str) -> str:
    text = raw.strip()
    if not text:
        return ""

    # 1. Chrome/Edge/Firefox "Copy as fetch" -> extract headers JSON object
    fetch_match = re.search(r'(?:"headers"|\'headers\'|\bheaders)\s*:\s*\{', text)
    if fetch_match:
        brace_idx = text.find("{", fetch_match.start())
        obj_str = _extract_balanced_braces(text, brace_idx) if brace_idx != -1 else None
        if obj_str:
            cleaned = re.sub(r",\s*\}", "}", obj_str)
            try:
                parsed = json.loads(cleaned)
                if isinstance(parsed, dict):
                    lines = [
                        f"{str(k).strip()}: {str(v).strip()}"
                        for k, v in parsed.items()
                        if str(k).strip() and not str(k).strip().startswith(":") and v is not None
                    ]
                    if lines:
                        return "\n".join(lines)
            except Exception:
                pass

    if text.startswith("{") and text.endswith("}"):
        try:
            parsed = json.loads(re.sub(r",\s*\}", "}", text))
            if isinstance(parsed, dict):
                if isinstance(parsed.get("headers"), dict):
                    parsed = parsed["headers"]
                lines = [
                    f"{str(k).strip()}: {str(v).strip()}"
                    for k, v in parsed.items()
                    if str(k).strip() and not str(k).strip().startswith(":") and v is not None
                ]
                if lines:
                    return "\n".join(lines)
        except Exception:
            pass

    # 2. Chrome/Edge/Firefox "Copy as cURL" (bash or cmd)
    if re.match(r"^\s*curl\b", text, re.IGNORECASE) or (" -H " in text or " --header " in text):
        curl_text = text
        # Unescape Windows cmd.exe caret-escaped cURL output (`^"`, `^\`, `^&`, `^^`, `^\n`)
        if '^"' in curl_text or "^\r\n" in curl_text or "^\n" in curl_text:
            curl_text = re.sub(r"\^\r?\n", " ", curl_text)
            curl_text = re.sub(r"\^(.)", r"\1", curl_text)
        curl_text = re.sub(r"\\\r?\n", " ", curl_text)
        try:
            tokens = shlex.split(curl_text, posix=True)
        except ValueError:
            tokens = re.findall(r"'(?:[^'\\]|\\.)*'|\"(?:[^\"\\]|\\.)*\"|\S+", curl_text)
            tokens = [t[1:-1] if len(t) >= 2 and t[0] == t[-1] and t[0] in ("'", '"') else t for t in tokens]

        header_lines: list[str] = []
        i = 0
        while i < len(tokens):
            tok = tokens[i]
            if tok in ("-H", "--header") and i + 1 < len(tokens):
                hdr = tokens[i + 1].strip()
                if hdr and not hdr.startswith(":") and ":" in hdr:
                    header_lines.append(hdr)
                i += 2
            elif tok.startswith("--header="):
                hdr = tok.split("=", 1)[1].strip()
                if hdr and not hdr.startswith(":") and ":" in hdr:
                    header_lines.append(hdr)
                i += 1
            elif tok in ("-b", "--cookie") and i + 1 < len(tokens):
                cookie_val = tokens[i + 1].strip()
                if cookie_val:
                    header_lines.append(f"cookie: {cookie_val}")
                i += 2
            elif tok.startswith("--cookie="):
                cookie_val = tok.split("=", 1)[1].strip()
                if cookie_val:
                    header_lines.append(f"cookie: {cookie_val}")
                i += 1
            else:
                i += 1
        if header_lines:
            return "\n".join(header_lines)

    # 3. Raw DevTools Request Headers: strip HTTP/2 pseudo-headers if present
    cleaned_lines = [
        line.strip()
        for line in text.splitlines()
        if line.strip() and not line.lstrip().startswith(":")
    ]
    return "\n".join(cleaned_lines)


def handle_auth_browser(params: dict[str, Any]) -> dict[str, Any]:
    headers_raw = _normalize_browser_headers(params.get("headers_raw", ""))
    if not headers_raw:
        raise ValueError("Request headers cannot be empty")
    ytmusicapi.setup(filepath=str(BROWSER_AUTH_PATH), headers_raw=headers_raw)
    reload_yt()
    return handle_auth_status({})


def handle_auth_oauth_start(params: dict[str, Any]) -> dict[str, Any]:
    client_id = str(params.get("client_id") or "").strip()
    client_secret = str(params.get("client_secret") or "").strip()
    if not client_id or not client_secret:
        saved = _load_saved_oauth_creds()
        if saved is not None:
            saved_id, saved_sec = saved
            client_id = client_id or saved_id
            client_secret = client_secret or saved_sec
    if not client_id or not client_secret:
        raise ValueError("Client ID and Client Secret are required")
    creds = OAuthCredentials(client_id=client_id, client_secret=client_secret)
    code = creds.get_code()
    OAUTH_CREDS_PATH.write_text(
        json.dumps({"client_id": client_id, "client_secret": client_secret}),
        encoding="utf-8",
    )
    _pending_oauth["creds"] = creds
    _pending_oauth["device_code"] = code["device_code"]
    return {
        "verification_url": code["verification_url"],
        "verification_url_complete": code.get("verification_url_complete"),
        "user_code": code["user_code"],
        "device_code": code["device_code"],
        "expires_in": int(code.get("expires_in", 1800)),
        "interval": int(code.get("interval", 5)),
    }


def handle_auth_oauth_finish(params: dict[str, Any]) -> dict[str, Any]:
    creds = _pending_oauth.get("creds")
    device_code = params.get("device_code") or _pending_oauth.get("device_code")
    if not creds or not device_code:
        raise ValueError("Start OAuth authorization first")
    token = creds.token_from_code(device_code)
    token["expires_at"] = int(time.time()) + int(token.get("expires_in", 3600))
    OAUTH_AUTH_PATH.write_text(json.dumps(token, indent=2), encoding="utf-8")
    reload_yt()
    return handle_auth_status({})


def handle_auth_logout(_params: dict[str, Any]) -> dict[str, Any]:
    for path in (BROWSER_AUTH_PATH, OAUTH_AUTH_PATH):
        if path.exists():
            path.unlink()
    reload_yt()
    return handle_auth_status({})


def handle_get_home(params: dict[str, Any]) -> list[dict[str, Any]]:
    yt, _ = get_yt()
    limit = int(params.get("limit", 12))
    raw_shelves = yt.get_home(limit=limit) or []
    shelves = []
    for shelf in raw_shelves:
        contents = shelf.get("contents") or []
        tracks = []
        items = []
        for entry in contents:
            if not isinstance(entry, dict):
                continue
            if entry.get("videoId") and not entry.get("playlistId"):
                t = norm_track(entry)
                if t:
                    tracks.append(t)
            c = norm_card(entry)
            if c:
                items.append(c)
        if items or tracks:
            shelves.append(
                {
                    "title": str(shelf.get("title") or "Recommended"),
                    "browse_id": shelf.get("browseId"),
                    "params": shelf.get("params"),
                    "items": items,
                    "tracks": tracks,
                }
            )
    if len(shelves) < 11:
        existing_titles = {s["title"].lower() for s in shelves}
        curated = [
            ("Cozy Acoustic", "acoustic unplugged playlist", "playlists"),
            ("Bollywood Essentials", "top bollywood hits", "albums"),
            ("Late Night Chill", "late night lofi chill", "playlists"),
            ("Workout Energy", "workout gym hits", "playlists"),
            ("Throwback Classics", "90s 2000s retro hits", "albums"),
            ("Popular Artists", "top global music artists", "artists"),
        ]
        missing = [c for c in curated if c[0].lower() not in existing_titles]

        def _fetch_curated(spec: tuple[str, str, str]) -> dict[str, Any] | None:
            title, query, flt = spec
            try:
                rows = yt.search(query, filter=flt, limit=10) or []
                cards = [c for r in rows if (c := norm_card(r)) is not None][:10]
                if len(cards) >= 3:
                    return {
                        "title": title,
                        "browse_id": None,
                        "params": None,
                        "items": cards,
                        "tracks": [],
                    }
            except Exception:
                return None
            return None

        if missing:
            with concurrent.futures.ThreadPoolExecutor(max_workers=min(6, len(missing))) as pool:
                for shelf in pool.map(_fetch_curated, missing):
                    if shelf and shelf["title"].lower() not in existing_titles:
                        existing_titles.add(shelf["title"].lower())
                        shelves.append(shelf)
    return shelves


def handle_get_explore(params: dict[str, Any]) -> dict[str, Any]:
    yt, _ = get_yt()
    country = str(params.get("country") or "ZZ")
    charts = yt.get_charts(country=country) or {}
    moods = yt.get_mood_categories() or {}

    def _chart_tracks(section_key: str) -> list[dict[str, Any]]:
        sec = charts.get(section_key)
        rows = sec.get("items", sec) if isinstance(sec, dict) else sec
        if not isinstance(rows, list):
            return []
        out = []
        for r in rows:
            if isinstance(r, dict):
                t = norm_track(r)
                if t:
                    out.append(t)
        return out

    def _chart_cards(section_key: str) -> list[dict[str, Any]]:
        sec = charts.get(section_key)
        rows = sec.get("items", sec) if isinstance(sec, dict) else sec
        if not isinstance(rows, list):
            return []
        out = []
        for r in rows:
            if isinstance(r, dict):
                c = norm_card(r)
                if c:
                    out.append(c)
        return out

    mood_groups = []
    for group_title, entries in moods.items():
        if not isinstance(entries, list):
            continue
        mood_items = [
            {"title": str(m.get("title", "")), "params": str(m.get("params", ""))}
            for m in entries
            if isinstance(m, dict) and m.get("title") and m.get("params")
        ]
        if mood_items:
            mood_groups.append({"title": str(group_title), "items": mood_items})

    return {
        "country": country,
        "chart_songs": _chart_tracks("songs"),
        "chart_videos": _chart_cards("videos"),
        "chart_artists": _chart_cards("artists"),
        "trending": _chart_tracks("trending"),
        "mood_groups": mood_groups,
    }


def handle_get_mood_playlists(params: dict[str, Any]) -> list[dict[str, Any]]:
    yt, _ = get_yt()
    raw = yt.get_mood_playlists(str(params["params"])) or []
    return [c for r in raw if (c := norm_card(r)) is not None]


def handle_get_search_suggestions(params: dict[str, Any]) -> list[str]:
    yt, _ = get_yt()
    q = str(params.get("query") or "").strip()
    if not q:
        return []
    res = yt.get_search_suggestions(q) or []
    return [str(x) for x in res if isinstance(x, str)]


def handle_search(params: dict[str, Any]) -> dict[str, Any]:
    yt, _ = get_yt()
    query = str(params.get("query") or "").strip()
    flt = params.get("filter")
    scope = params.get("scope")
    limit = int(params.get("limit", 25))

    song_results: list[dict[str, Any]] = []
    if flt is None and scope is None:
        # Unfiltered search strips artists on songs; fetch song metadata in parallel for top & full results
        with concurrent.futures.ThreadPoolExecutor(max_workers=2) as search_pool:
            fut_all = search_pool.submit(yt.search, query, filter=flt, scope=scope, limit=limit)
            fut_songs = search_pool.submit(yt.search, query, filter="songs", limit=min(max(limit, 8), 25))
            results = fut_all.result() or []
            try:
                song_results = fut_songs.result() or []
            except Exception:
                song_results = []
    else:
        results = yt.search(query, filter=flt, scope=scope, limit=limit) or []

    song_by_vid: dict[str, dict[str, Any]] = {}
    ordered_song_results: list[dict[str, Any]] = []
    for sr in song_results:
        if isinstance(sr, dict) and sr.get("videoId"):
            nt = norm_track(sr)
            if nt:
                nt["result_type"] = "song"
                song_by_vid[nt["video_id"]] = nt
                ordered_song_results.append(nt)

    top_result = None
    song_tracks: list[dict[str, Any]] = []
    other_tracks: list[dict[str, Any]] = []
    seen_song_vids: set[str] = set()
    seen_other_vids: set[str] = set()
    albums = []
    artists = []
    playlists = []
    podcasts = []

    for r in results:
        if not isinstance(r, dict):
            continue
        cat = str(r.get("category") or "").lower()
        rt = str(r.get("resultType") or "").lower()
        if "top result" in cat and top_result is None:
            top_result = norm_card(r)
        if rt == "song":
            t = norm_track(r)
            if t:
                t["result_type"] = "song"
                if not t["artists"] and t["video_id"] in song_by_vid:
                    t = song_by_vid[t["video_id"]]
                if t["video_id"] not in seen_song_vids:
                    seen_song_vids.add(t["video_id"])
                    song_tracks.append(t)
        elif rt in ("video", "episode"):
            t = norm_track(r)
            if t:
                t["result_type"] = rt
                if t["video_id"] not in seen_other_vids:
                    seen_other_vids.add(t["video_id"])
                    other_tracks.append(t)
        elif rt == "album":
            c = norm_card(r)
            if c:
                albums.append(c)
        elif rt == "artist":
            c = norm_card(r)
            if c:
                artists.append(c)
        elif rt in ("playlist", "community_playlist", "featured_playlist"):
            c = norm_card(r)
            if c:
                playlists.append(c)
        elif rt == "podcast":
            c = norm_card(r)
            if c:
                podcasts.append(c)
        else:
            c = norm_card(r)
            if c:
                playlists.append(c)

    if flt is None and ordered_song_results:
        for nt in ordered_song_results:
            if nt["video_id"] not in seen_song_vids:
                seen_song_vids.add(nt["video_id"])
                song_tracks.append(nt)

    # Propagate explicit flag across duplicate uploads of the same song and deduplicate strictly
    explicit_keys: set[str] = set()
    for t in song_tracks + other_tracks:
        if t.get("is_explicit") and not _is_clean_edit_title(t.get("title", "")):
            explicit_keys.add(_canonical_track_key(t.get("title", ""), t.get("artists") or []))
    if top_result and top_result.get("is_explicit") and not _is_clean_edit_title(top_result.get("title", "")):
        sub_parts = re.split(r"[·•]", str(top_result.get("subtitle") or ""))
        art_guess = sub_parts[1].strip() if len(sub_parts) > 1 else ""
        if art_guess:
            explicit_keys.add(_canonical_track_key(top_result.get("title", ""), [{"name": art_guess}]))

    def _apply_explicit(t: dict[str, Any]) -> dict[str, Any]:
        if t.get("is_explicit") or _is_clean_edit_title(t.get("title", "")):
            return t
        if _canonical_track_key(t.get("title", ""), t.get("artists") or []) in explicit_keys:
            return {**t, "is_explicit": True}
        return t

    deduped_songs: list[dict[str, Any]] = []
    song_key_idx: dict[str, int] = {}
    for raw_t in song_tracks:
        t = _apply_explicit(raw_t)
        key = _canonical_track_key(t.get("title", ""), t.get("artists") or [])
        if key not in song_key_idx:
            song_key_idx[key] = len(deduped_songs)
            deduped_songs.append(t)
        else:
            cur = deduped_songs[song_key_idx[key]]
            cur_score = (4 if cur.get("is_explicit") else 0) + (2 if cur.get("album") else 0) + (1 if cur.get("duration_seconds") else 0)
            cand_score = (4 if t.get("is_explicit") else 0) + (2 if t.get("album") else 0) + (1 if t.get("duration_seconds") else 0)
            if cand_score > cur_score:
                deduped_songs[song_key_idx[key]] = t
            elif t.get("is_explicit") and not cur.get("is_explicit"):
                deduped_songs[song_key_idx[key]] = {**cur, "is_explicit": True}

    # Always prioritize official YTM songs ahead of fallback YouTube videos/episodes
    tracks = list(deduped_songs)
    seen_vids = {t["video_id"] for t in tracks}
    seen_other_keys: set[str] = set()
    for raw_ot in other_tracks:
        ot = _apply_explicit(raw_ot)
        key = _canonical_track_key(ot.get("title", ""), ot.get("artists") or [])
        if ot["video_id"] not in seen_vids and key not in song_key_idx and key not in seen_other_keys:
            seen_vids.add(ot["video_id"])
            seen_other_keys.add(key)
            tracks.append(ot)

    if flt is None:
        best_song = deduped_songs[0] if deduped_songs else None
        if best_song and (top_result is None or str(top_result.get("kind") or "").lower() in ("video", "song")):
            artist_line = ", ".join(
                a["name"] for a in (best_song.get("artists") or []) if a.get("name")
            )
            sub_parts = ["Song"]
            if artist_line:
                sub_parts.append(artist_line)
            if best_song.get("album") and best_song["album"].get("name"):
                sub_parts.append(best_song["album"]["name"])
            top_result = {
                "kind": "song",
                "id": best_song["video_id"],
                "title": best_song["title"],
                "subtitle": " · ".join(sub_parts),
                "thumbnail_url": best_song.get("thumbnail_url"),
                "browse_id": None,
                "video_id": best_song["video_id"],
                "playlist_id": best_song.get("playlist_id"),
                "params": None,
                "is_explicit": bool(best_song.get("is_explicit", False)),
                "rank": None,
                "trend": None,
            }

    return {
        "query": query,
        "filter": flt,
        "scope": scope,
        "top_result": top_result,
        "tracks": tracks,
        "albums": albums,
        "artists": artists,
        "playlists": playlists,
        "podcasts": podcasts,
    }


def handle_get_album(params: dict[str, Any]) -> dict[str, Any]:
    yt, _ = get_yt()
    browse_id = str(params["browse_id"])
    raw = yt.get_album(browse_id)
    album_ref = {"name": str(raw.get("title") or "Album"), "id": browse_id}
    header_artists = norm_artists(raw.get("artists"))

    def _fill_artists(nt: dict[str, Any]) -> dict[str, Any]:
        arts = nt.get("artists") or []
        only_placeholder = not arts or (
            len(arts) == 1
            and not arts[0].get("id")
            and str(arts[0].get("name") or "").strip().lower() in ("", "artist", "unknown artist")
        )
        if only_placeholder and header_artists:
            nt["artists"] = list(header_artists)
        return nt

    tracks = []
    for t in raw.get("tracks") or []:
        if isinstance(t, dict):
            nt = norm_track(t, default_album=album_ref)
            if nt:
                if not nt.get("thumbnail_url"):
                    nt["thumbnail_url"] = best_thumb(raw.get("thumbnails"), 360)
                tracks.append(_fill_artists(nt))
    audio_pl_id = raw.get("audioPlaylistId")
    expected_count = 0
    try:
        expected_count = int(raw.get("trackCount") or 0)
    except Exception:
        expected_count = 0
    if audio_pl_id and ((expected_count > len(tracks)) or (expected_count == 0 and 2 <= len(tracks) <= 10)):
        try:
            full_pl = yt.get_playlist(str(audio_pl_id), limit=200)
            seen_vids: set[str] = set()
            full_tracks = []
            for t in (full_pl or {}).get("tracks") or []:
                if isinstance(t, dict):
                    nt = norm_track(t, default_album=album_ref)
                    if nt and nt["video_id"] not in seen_vids:
                        seen_vids.add(nt["video_id"])
                        if not nt.get("thumbnail_url"):
                            nt["thumbnail_url"] = best_thumb(raw.get("thumbnails"), 360)
                        full_tracks.append(_fill_artists(nt))
            if len(full_tracks) > len(tracks):
                tracks = full_tracks
        except Exception:
            pass
    other_versions = [c for v in (raw.get("other_versions") or []) if (c := norm_card(v)) is not None]
    return {
        "browse_id": browse_id,
        "title": str(raw.get("title") or "Unknown Album"),
        "album_type": raw.get("type"),
        "year": str(raw["year"]) if raw.get("year") is not None else None,
        "description": raw.get("description"),
        "duration": raw.get("duration"),
        "track_count": raw.get("trackCount"),
        "audio_playlist_id": raw.get("audioPlaylistId"),
        "thumbnail_url": best_thumb(raw.get("thumbnails"), 1200),
        "artists": header_artists,
        "tracks": tracks,
        "other_versions": other_versions,
        "like_status": raw.get("likeStatus"),
    }


def handle_get_artist(params: dict[str, Any]) -> dict[str, Any]:
    yt, _ = get_yt()
    channel_id = str(params["channel_id"])
    raw = yt.get_artist(channel_id)

    def _sec_results(key: str) -> tuple[list[dict[str, Any]], str | None, str | None]:
        sec = raw.get(key)
        if not isinstance(sec, dict):
            return [], None, None
        return (
            sec.get("results") or [],
            sec.get("browseId"),
            sec.get("params"),
        )

    song_rows, songs_browse_id, _ = _sec_results("songs")
    album_rows, albums_browse_id, albums_params = _sec_results("albums")
    single_rows, singles_browse_id, singles_params = _sec_results("singles")
    video_rows, _, _ = _sec_results("videos")
    related_rows, _, _ = _sec_results("related")

    if songs_browse_id and len(song_rows) < 20:
        try:
            pl_songs = (yt.get_playlist(str(songs_browse_id), limit=50) or {}).get("tracks") or []
            seen_s = {r.get("videoId") for r in song_rows if isinstance(r, dict)}
            for ps in pl_songs:
                if isinstance(ps, dict) and ps.get("videoId") and ps.get("videoId") not in seen_s:
                    seen_s.add(ps["videoId"])
                    song_rows.append(ps)
        except Exception:
            pass
    if albums_params and len(album_rows) <= 10:
        try:
            extra_alb = yt.get_artist_albums(channel_id, str(albums_params), limit=50) or []
            if len(extra_alb) > len(album_rows):
                album_rows = extra_alb
        except Exception:
            pass
    if singles_params and len(single_rows) <= 10:
        try:
            extra_sng = yt.get_artist_albums(channel_id, str(singles_params), limit=50) or []
            if len(extra_sng) > len(single_rows):
                single_rows = extra_sng
        except Exception:
            pass

    return {
        "channel_id": str(raw.get("channelId") or channel_id),
        "name": str(raw.get("name") or "Artist"),
        "description": raw.get("description"),
        "subscribers": None,
        "views": None,
        "subscribed": bool(raw.get("subscribed", False)),
        "shuffle_id": raw.get("shuffleId"),
        "radio_id": raw.get("radioId"),
        "thumbnail_url": best_thumb(raw.get("thumbnails") or raw.get("thumbnail"), 720),
        "top_songs": [nt for r in song_rows if (nt := norm_track(r)) is not None],
        "songs_browse_id": songs_browse_id,
        "albums": [c for r in album_rows if (c := norm_card(r)) is not None],
        "albums_browse_id": albums_browse_id,
        "albums_params": albums_params,
        "singles": [c for r in single_rows if (c := norm_card(r)) is not None],
        "singles_browse_id": singles_browse_id,
        "singles_params": singles_params,
        "videos": [c for r in video_rows if (c := norm_card(r)) is not None],
        "related": [c for r in related_rows if (c := norm_card(r)) is not None],
    }


def handle_get_artist_albums(params: dict[str, Any]) -> list[dict[str, Any]]:
    yt, _ = get_yt()
    raw = yt.get_artist_albums(str(params["channel_id"]), str(params["params"]), limit=100) or []
    return [c for r in raw if (c := norm_card(r)) is not None]


def handle_get_playlist(params: dict[str, Any]) -> dict[str, Any]:
    yt, _ = get_yt()
    playlist_id = str(params["playlist_id"])
    raw = yt.get_playlist(playlist_id, limit=200, related=True)
    author = raw.get("author")
    if isinstance(author, dict):
        author = author.get("name")
    if isinstance(author, str) and author.strip().lower() in ("youtube music", "youtube"):
        author = "Resona Editorial"
    tracks = [nt for t in (raw.get("tracks") or []) if isinstance(t, dict) and (nt := norm_track(t)) is not None]
    related = [c for r in (raw.get("related") or []) if (c := norm_card(r)) is not None]
    return {
        "id": str(raw.get("id") or playlist_id),
        "title": str(raw.get("title") or "Playlist"),
        "description": raw.get("description"),
        "author": str(author) if author else None,
        "year": str(raw["year"]) if raw.get("year") is not None else None,
        "duration": raw.get("duration"),
        "track_count": raw.get("trackCount"),
        "privacy": raw.get("privacy"),
        "owned": bool(raw.get("owned", False)),
        "thumbnail_url": best_thumb(raw.get("thumbnails"), 1200),
        "tracks": tracks,
        "related": related,
    }


def handle_get_watch_playlist(params: dict[str, Any]) -> dict[str, Any]:
    yt, _ = get_yt()
    vid = params.get("video_id")
    pid = params.get("playlist_id")
    limit = int(params.get("limit", 25))
    radio = bool(params.get("radio", False))
    shuffle = bool(params.get("shuffle", False))
    try:
        raw = yt.get_watch_playlist(
            videoId=vid,
            playlistId=pid,
            limit=limit,
            radio=radio,
            shuffle=shuffle,
        ) or {}
    except Exception:
        # Artist shuffleId (RDAO...) and some mixes reject explicit radio/shuffle params
        raw = yt.get_watch_playlist(
            videoId=vid,
            playlistId=pid,
            limit=limit,
        ) or {}

    tracks = []
    for t in raw.get("tracks") or []:
        if not isinstance(t, dict):
            continue
        # Watch tracks store duration under `length` sometimes
        if not t.get("duration") and t.get("length"):
            t = dict(t)
            t["duration"] = t["length"]
        nt = norm_track(t)
        if nt:
            tracks.append(nt)
    if shuffle and len(tracks) > 1:
        random.shuffle(tracks)
    return {
        "playlist_id": raw.get("playlistId"),
        "lyrics_id": raw.get("lyrics"),
        "related_browse_id": raw.get("related"),
        "tracks": tracks,
    }


def handle_get_lyrics(params: dict[str, Any]) -> dict[str, Any]:
    yt, _ = get_yt()
    lyrics_id = params.get("lyrics_id") or params.get("browse_id")
    if not lyrics_id and params.get("video_id"):
        watch = yt.get_watch_playlist(videoId=str(params["video_id"]), limit=5) or {}
        lyrics_id = watch.get("lyrics")
    if not lyrics_id:
        return {"has_timestamps": False, "lines": [], "source": None}
    raw = yt.get_lyrics(str(lyrics_id), timestamps=True)
    if not raw:
        return {"has_timestamps": False, "lines": [], "source": None}
    has_ts = bool(raw.get("hasTimestamps", False))
    lines_out = []
    lyrics_val = raw.get("lyrics")
    if isinstance(lyrics_val, list):
        for ln in lyrics_val:
            if hasattr(ln, "text"):
                lines_out.append(
                    {
                        "text": str(ln.text),
                        "start_ms": getattr(ln, "start_time", None),
                        "end_ms": getattr(ln, "end_time", None),
                    }
                )
            elif isinstance(ln, dict):
                lines_out.append(
                    {
                        "text": str(ln.get("text", "")),
                        "start_ms": ln.get("start_time"),
                        "end_ms": ln.get("end_time"),
                    }
                )
    elif isinstance(lyrics_val, str):
        for line in lyrics_val.splitlines():
            lines_out.append({"text": line, "start_ms": None, "end_ms": None})
    return {
        "has_timestamps": has_ts,
        "lines": lines_out,
        "source": raw.get("source"),
    }


def handle_get_podcast(params: dict[str, Any]) -> dict[str, Any]:
    yt, _ = get_yt()
    pid = str(params["podcast_id"])
    raw = yt.get_podcast(pid, limit=100)
    author = raw.get("author")
    if isinstance(author, dict):
        author = author.get("name")
    if isinstance(author, str) and author.strip().lower() in ("youtube music", "youtube"):
        author = "Resona Editorial"
    episodes = []
    for ep in raw.get("episodes") or []:
        if isinstance(ep, dict) and ep.get("videoId"):
            episodes.append(
                {
                    "video_id": str(ep["videoId"]),
                    "title": str(ep.get("title") or "Episode"),
                    "date": ep.get("date"),
                    "duration": ep.get("duration"),
                    "description": ep.get("description"),
                    "thumbnail_url": best_thumb(ep.get("thumbnails"), 900),
                }
            )
    return {
        "id": pid,
        "title": str(raw.get("title") or "Podcast"),
        "author": str(author) if author else None,
        "description": raw.get("description"),
        "thumbnail_url": best_thumb(raw.get("thumbnails"), 1200),
        "episodes": episodes,
    }


def handle_get_library(params: dict[str, Any]) -> dict[str, Any]:
    yt, mode = get_yt()
    if mode == "guest":
        return {
            "playlists": [],
            "songs": [],
            "albums": [],
            "artists": [],
            "subscriptions": [],
            "podcasts": [],
            "history": [],
            "uploads": [],
        }
    order = params.get("order")  # "a_to_z", "z_to_a", "recently_added"
    playlists = [c for p in (yt.get_library_playlists(limit=50) or []) if (c := norm_card(p)) is not None]
    songs = [t for s in (yt.get_library_songs(limit=100, order=order) or []) if (t := norm_track(s)) is not None]
    albums = [c for a in (yt.get_library_albums(limit=50, order=order) or []) if (c := norm_card(a)) is not None]
    artists = [c for a in (yt.get_library_artists(limit=50, order=order) or []) if (c := norm_card(a)) is not None]
    subscriptions = [c for a in (yt.get_library_subscriptions(limit=50, order=order) or []) if (c := norm_card(a)) is not None]
    podcasts = [c for p in (yt.get_library_podcasts(limit=50, order=order) or []) if (c := norm_card(p)) is not None]
    history = [t for h in (yt.get_history() or []) if (t := norm_track(h)) is not None]
    uploads = [t for u in (yt.get_library_upload_songs(limit=50, order=order) or []) if (t := norm_track(u)) is not None]
    return {
        "playlists": playlists,
        "songs": songs,
        "albums": albums,
        "artists": artists,
        "subscriptions": subscriptions,
        "podcasts": podcasts,
        "history": history,
        "uploads": uploads,
    }


def handle_rate_song(params: dict[str, Any]) -> dict[str, Any]:
    yt, _ = get_yt()
    yt.rate_song(str(params["video_id"]), str(params.get("rating", "LIKE")))
    return {"ok": True}


def handle_rate_playlist(params: dict[str, Any]) -> dict[str, Any]:
    yt, _ = get_yt()
    yt.rate_playlist(str(params["playlist_id"]), str(params.get("rating", "LIKE")))
    return {"ok": True}


def handle_subscribe_artists(params: dict[str, Any]) -> dict[str, Any]:
    yt, _ = get_yt()
    ids = [str(x) for x in params.get("channel_ids", [])]
    if params.get("unsubscribe"):
        yt.unsubscribe_artists(ids)
    else:
        yt.subscribe_artists(ids)
    return {"ok": True}


def handle_create_playlist(params: dict[str, Any]) -> dict[str, Any]:
    yt, _ = get_yt()
    res = yt.create_playlist(
        title=str(params["title"]),
        description=str(params.get("description") or ""),
        privacy_status=str(params.get("privacy") or "PRIVATE"),
        video_ids=params.get("video_ids"),
    )
    return {"id": res if isinstance(res, str) else str(res)}


def handle_edit_playlist(params: dict[str, Any]) -> dict[str, Any]:
    yt, _ = get_yt()
    yt.edit_playlist(
        playlistId=str(params["playlist_id"]),
        title=params.get("title"),
        description=params.get("description"),
        privacyStatus=params.get("privacy"),
    )
    return {"ok": True}


def handle_delete_playlist(params: dict[str, Any]) -> dict[str, Any]:
    yt, _ = get_yt()
    yt.delete_playlist(str(params["playlist_id"]))
    return {"ok": True}


def handle_add_playlist_items(params: dict[str, Any]) -> dict[str, Any]:
    yt, _ = get_yt()
    yt.add_playlist_items(
        playlistId=str(params["playlist_id"]),
        videoIds=[str(v) for v in params.get("video_ids", [])],
        duplicates=bool(params.get("duplicates", False)),
    )
    return {"ok": True}


def handle_remove_playlist_items(params: dict[str, Any]) -> dict[str, Any]:
    yt, _ = get_yt()
    videos = [
        {"videoId": str(v["video_id"]), "setVideoId": str(v["set_video_id"])}
        for v in params.get("videos", [])
        if v.get("video_id") and v.get("set_video_id")
    ]
    yt.remove_playlist_items(str(params["playlist_id"]), videos)
    return {"ok": True}


def _ytdl_base_opts(quality: str, stream_only: bool = False) -> dict[str, Any]:
    if stream_only:
        fmt = (
            "bestaudio[ext=m4a][protocol^=http]/bestaudio[ext=webm][protocol^=http]/bestaudio[protocol^=http]/bestaudio[ext=m4a]/bestaudio/best"
            if quality == "best"
            else "worstaudio[ext=m4a][protocol^=http]/bestaudio[abr<=96][protocol^=http]/bestaudio[protocol^=http]/bestaudio[ext=m4a]/bestaudio/best"
        )
    else:
        fmt = (
            "bestaudio[ext=m4a]/bestaudio[acodec^=mp4a]/bestaudio[ext=mp3]/bestaudio[ext=ogg]/bestaudio[ext=flac]/bestaudio/best"
            if quality == "best"
            else "worstaudio[ext=m4a]/bestaudio[abr<=96][ext=m4a]/bestaudio[ext=m4a]/bestaudio[ext=mp3]/bestaudio/best"
        )
    opts: dict[str, Any] = {
        "format": fmt,
        "quiet": True,
        "no_warnings": True,
        "noprogress": True,
        "no_color": True,
        "noplaylist": True,
        "extract_flat": False,
        "remote_components": ["ejs:github"],
        "http_chunk_size": 1048576,
        "concurrent_fragment_downloads": 4,
        "retries": 3,
        "fragment_retries": 3,
    }
    node_path = _find_node_path()
    if node_path:
        opts["js_runtimes"] = {"node": {"path": node_path}}
    return opts


def _verify_range_probe(stream_url: str, headers: dict[str, str], filesize: int | None) -> bool:
    if not _is_safe_https_url(stream_url):
        return False
    if filesize is not None and filesize <= 524_288:
        return True
    try:
        safe_headers = {k: v for k, v in headers.items() if "\r" not in str(v) and "\n" not in str(v)}
        req = urllib.request.Request(
            stream_url,
            headers={**safe_headers, "Range": "bytes=1200000-1208191" if (filesize or 0) > 1_300_000 else "bytes=524288-525311"},
        )
        with urllib.request.urlopen(req, timeout=4.0) as resp:
            return resp.status in (200, 206) and len(resp.read(1024)) > 0
    except Exception:
        return False


def handle_resolve_stream(params: dict[str, Any]) -> dict[str, Any]:
    video_id = str(params["video_id"]).strip()
    if not _is_valid_video_id(video_id):
        raise ValueError("Invalid video_id")
    quality = str(params.get("quality") or "best")
    dest_dir_raw = params.get("dest_dir")
    if dest_dir_raw:
        existing = _find_cached_audio(Path(str(dest_dir_raw)), video_id)
        if existing is not None:
            return {
                "video_id": video_id,
                "url": "",
                "http_headers": {},
                "ext": existing.suffix.lstrip(".") or "m4a",
                "local_path": str(existing),
                "filesize": existing.stat().st_size,
                "abr_kbps": None,
                "duration_seconds": None,
                "expires_at_epoch": int(time.time()) + 12 * 3600,
            }

    url = f"https://music.youtube.com/watch?v={video_id}"
    base = _ytdl_base_opts(quality, stream_only=True)
    audio_only_fmt = (
        "bestaudio[ext=m4a][protocol^=http]/bestaudio[acodec^=mp4a][protocol^=http]/bestaudio[protocol^=http]"
        if quality == "best"
        else "worstaudio[ext=m4a][protocol^=http]/bestaudio[abr<=96][protocol^=http]/bestaudio[protocol^=http]"
    )
    strategies: list[dict[str, Any]] = [
        {
            "format": audio_only_fmt,
            "quiet": True,
            "no_warnings": True,
            "noprogress": True,
            "no_color": True,
            "noplaylist": True,
            "skip_download": True,
            "extractor_args": {"youtube": {"player_client": ["android_sdkless"]}},
        },
        {**base, "skip_download": True},
        {
            **base,
            "skip_download": True,
            "extractor_args": {"youtube": {"player_client": ["ios", "web_safari"]}},
            "format": audio_only_fmt,
        },
        {
            **base,
            "skip_download": True,
            "extractor_args": {"youtube": {"player_client": ["android_vr"]}},
            "format": f"{audio_only_fmt}/18/best[ext=mp4]/bestaudio/best",
        },
    ]

    last_exc: Exception | None = None
    info: dict[str, Any] | None = None
    stream_url: str | None = None
    http_headers: dict[str, str] = {}
    ext: str | None = None
    filesize: int | None = None

    for ydl_opts in strategies:
        try:
            with yt_dlp.YoutubeDL(ydl_opts) as ydl:
                cand = ydl.extract_info(url, download=False)
            fmt_obj: dict[str, Any] = cand
            cand_url = cand.get("url")
            cand_hdrs = cand.get("http_headers") or {}
            cand_ext = cand.get("ext")
            cand_size = cand.get("filesize") or cand.get("filesize_approx")
            if not cand_url and cand.get("requested_formats"):
                fmt_obj = cand["requested_formats"][0]
                cand_url = fmt_obj.get("url")
                cand_hdrs = fmt_obj.get("http_headers") or cand_hdrs
                cand_ext = fmt_obj.get("ext") or cand_ext
                cand_size = fmt_obj.get("filesize") or fmt_obj.get("filesize_approx") or cand_size
            proto = str(fmt_obj.get("protocol") or cand.get("protocol") or "")
            frags = fmt_obj.get("fragments") or cand.get("fragments")
            # Require a true progressive HTTP audio stream (skip HLS m3u8 / segmented DASH manifests)
            if (
                cand_url
                and ".m3u8" not in cand_url
                and "/manifest/" not in cand_url
                and proto not in ("m3u8", "m3u8_native", "http_dash_segments")
                and not frags
            ):
                hdrs_clean = {str(k): str(v) for k, v in cand_hdrs.items() if k and v}
                size_int = int(cand_size) if cand_size else None
                if _verify_range_probe(str(cand_url), hdrs_clean, size_int):
                    info = cand
                    stream_url = str(cand_url)
                    http_headers = hdrs_clean
                    ext = cand_ext
                    filesize = size_int
                    break
        except Exception as exc:
            last_exc = exc
            continue

    if info is None or not stream_url:
        # Fallback to full verified download if all progressive Range URLs rejected chunk 2
        return handle_fetch_audio({**params, "prefetch": False})

    return {
        "video_id": video_id,
        "url": stream_url,
        "http_headers": http_headers,
        "ext": ext,
        "local_path": None,
        "filesize": filesize,
        "abr_kbps": info.get("abr"),
        "duration_seconds": info.get("duration"),
        "expires_at_epoch": int(time.time()) + 4 * 3600,
    }


def _video_lock(video_id: str) -> threading.Lock:
    with _fetch_locks_guard:
        lock = _fetch_locks.get(video_id)
        if lock is None:
            lock = threading.Lock()
            _fetch_locks[video_id] = lock
        return lock


class _PrefetchPreempted(Exception):
    pass


def _find_cached_audio(dest_dir: Path, video_id: str) -> Path | None:
    for ext in ("m4a", "mp3", "ogg", "opus", "flac", "aac", "mp4", "webm"):
        candidate = dest_dir / f"{video_id}.{ext}"
        try:
            if candidate.exists() and candidate.stat().st_size > 4096:
                return candidate
        except OSError:
            pass
    return None


def _clean_partial_files(dest_dir: Path, video_id: str) -> None:
    try:
        for p in dest_dir.glob(f"{video_id}.*.part*"):
            p.unlink(missing_ok=True)
    except OSError:
        pass


def handle_fetch_audio(params: dict[str, Any]) -> dict[str, Any]:
    global _active_seq
    video_id = str(params["video_id"]).strip()
    if not _is_valid_video_id(video_id):
        raise ValueError("Invalid video_id")
    quality = str(params.get("quality") or "best")
    is_prefetch = bool(params.get("prefetch", False))
    dest_dir = Path(str(params.get("dest_dir") or (CONFIG_DIR / "audio_cache")))
    dest_dir.mkdir(parents=True, exist_ok=True)

    with _active_seq_lock:
        if not is_prefetch:
            _active_seq += 1
        my_seq = _active_seq

    with _video_lock(video_id):
        existing = _find_cached_audio(dest_dir, video_id)
        if existing is not None:
            return {
                "video_id": video_id,
                "url": "",
                "ext": existing.suffix.lstrip(".") or "m4a",
                "local_path": str(existing),
                "abr_kbps": None,
                "duration_seconds": None,
                "expires_at_epoch": int(time.time()) + 12 * 3600,
            }

        def _hook(_status: dict[str, Any]) -> None:
            if is_prefetch:
                with _active_seq_lock:
                    if _active_seq != my_seq:
                        raise _PrefetchPreempted("Preempted by active track selection")

        base = _ytdl_base_opts(quality)
        strategies: list[dict[str, Any]] = [
            {},
            {
                "extractor_args": {"youtube": {"player_client": ["android_sdkless"]}},
                "http_chunk_size": 10485760,
            },
            {
                "extractor_args": {"youtube": {"player_client": ["web_safari"]}},
                "format": "234/233/bestaudio[ext=m4a]/bestaudio/best",
                "concurrent_fragment_downloads": 6,
            },
            {
                "format": "18/best[ext=mp4]/bestaudio[ext=m4a]/best",
                "http_chunk_size": 10485760,
            },
        ]

        url = f"https://music.youtube.com/watch?v={video_id}"
        last_exc: Exception | None = None
        info: dict[str, Any] | None = None
        local_file: Path | None = None

        for extra in strategies:
            if is_prefetch:
                with _active_seq_lock:
                    if _active_seq != my_seq:
                        raise RuntimeError("Prefetch cancelled")
            _clean_partial_files(dest_dir, video_id)
            ydl_opts = {
                **base,
                **extra,
                "outtmpl": str(dest_dir / f"{video_id}.%(ext)s"),
                "overwrites": True,
                "progress_hooks": [_hook],
            }
            try:
                with yt_dlp.YoutubeDL(ydl_opts) as ydl:
                    info = ydl.extract_info(url, download=True)
                    prepared = Path(ydl.prepare_filename(info))
                candidate = (
                    prepared
                    if prepared.exists() and prepared.stat().st_size > 4096
                    else _find_cached_audio(dest_dir, video_id)
                )
                if candidate is not None:
                    local_file = candidate
                    break
            except _PrefetchPreempted:
                raise RuntimeError("Prefetch cancelled")
            except Exception as exc:
                last_exc = exc
                continue

        if local_file is None or info is None:
            if last_exc is not None:
                raise last_exc
            raise RuntimeError(f"Audio download did not produce a playable file for {video_id}")

        stream_url = info.get("url")
        if not stream_url and info.get("requested_formats"):
            stream_url = info["requested_formats"][0].get("url")

        return {
            "video_id": video_id,
            "url": stream_url or "",
            "ext": info.get("ext") or local_file.suffix.lstrip(".") or "m4a",
            "local_path": str(local_file),
            "abr_kbps": info.get("abr"),
            "duration_seconds": info.get("duration"),
            "expires_at_epoch": int(time.time()) + 4 * 3600,
        }


HANDLERS = {
    "ping": handle_ping,
    "auth_status": handle_auth_status,
    "auth_browser": handle_auth_browser,
    "auth_oauth_start": handle_auth_oauth_start,
    "auth_oauth_finish": handle_auth_oauth_finish,
    "auth_logout": handle_auth_logout,
    "get_home": handle_get_home,
    "get_explore": handle_get_explore,
    "get_mood_playlists": handle_get_mood_playlists,
    "get_search_suggestions": handle_get_search_suggestions,
    "search": handle_search,
    "get_album": handle_get_album,
    "get_artist": handle_get_artist,
    "get_artist_albums": handle_get_artist_albums,
    "get_playlist": handle_get_playlist,
    "get_watch_playlist": handle_get_watch_playlist,
    "get_lyrics": handle_get_lyrics,
    "get_podcast": handle_get_podcast,
    "get_library": handle_get_library,
    "rate_song": handle_rate_song,
    "rate_playlist": handle_rate_playlist,
    "subscribe_artists": handle_subscribe_artists,
    "create_playlist": handle_create_playlist,
    "edit_playlist": handle_edit_playlist,
    "delete_playlist": handle_delete_playlist,
    "add_playlist_items": handle_add_playlist_items,
    "remove_playlist_items": handle_remove_playlist_items,
    "resolve_stream": handle_resolve_stream,
    "fetch_audio": handle_fetch_audio,
}


def dispatch(line: str) -> None:
    req_id = None
    try:
        req = json.loads(line)
        req_id = req.get("id")
        method = req.get("method")
        params = req.get("params") or {}
        handler = HANDLERS.get(method)
        if not handler:
            raise ValueError(f"Unknown RPC method: {method}")
        result = handler(params)
        resp = {"id": req_id, "ok": True, "result": result}
    except Exception as exc:
        resp = {"id": req_id, "ok": False, "error": str(exc)}
    payload = json.dumps(resp, ensure_ascii=False)
    with _stdout_lock:
        _rpc_out.write(payload + "\n")
        _rpc_out.flush()


def main() -> None:
    global _rpc_out
    if hasattr(sys.stdin, "reconfigure"):
        sys.stdin.reconfigure(encoding="utf-8")
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    _rpc_out = sys.stdout
    # Isolate the JSON-RPC pipe from accidental library writes to sys.stdout (e.g., yt-dlp).
    sys.stdout = sys.stderr
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
        for raw_line in sys.stdin:
            line = raw_line.strip()
            if not line:
                continue
            pool.submit(dispatch, line)


if __name__ == "__main__":
    main()
