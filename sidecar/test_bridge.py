"""End-to-end JSON-RPC verification script for sidecar/ytm_bridge.py."""

import json
import subprocess
import sys
from pathlib import Path


def call(proc: subprocess.Popen, req_id: int, method: str, params: dict) -> dict:
    payload = json.dumps({"id": req_id, "method": method, "params": params}) + "\n"
    assert proc.stdin is not None and proc.stdout is not None
    proc.stdin.write(payload)
    proc.stdin.flush()
    while True:
        line = proc.stdout.readline()
        if not line:
            raise RuntimeError(f"Sidecar exited prematurely while waiting for id={req_id} ({method})")
        msg = json.loads(line)
        if msg.get("id") == req_id:
            if not msg.get("ok"):
                raise RuntimeError(f"RPC {method} failed: {msg.get('error')}")
            return msg["result"]


def main() -> int:
    root = Path(__file__).resolve().parent.parent
    skip_audio = "--skip-audio" in sys.argv[1:]
    venv_py = root / ".venv" / "Scripts" / "python.exe"
    py = str(venv_py) if venv_py.is_file() else sys.executable
    bridge = root / "sidecar" / "ytm_bridge.py"

    proc = subprocess.Popen(
        [py, str(bridge)],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
    )

    try:
        import ytm_bridge
        assert ytm_bridge._strip_stats_text("92.5M monthly audience · 109K subscribers") == ""
        assert ytm_bridge._is_valid_video_id("qDIQ6HXu5Rg") is True
        assert ytm_bridge._is_valid_video_id("../secret") is False
        assert ytm_bridge._is_safe_https_url("https://rr1.googlevideo.com/videoplayback?id=1") is True
        assert ytm_bridge._is_safe_https_url("http://example.com/a") is False
        assert ytm_bridge._is_safe_https_url("https://example.com/a\r\nX: 1") is False
        assert ytm_bridge._canonical_track_key("Song XYZ (Explicit)", [{"name": "Artist X"}]) == ytm_bridge._canonical_track_key("Song XYZ (Official Video)", [{"name": "Artist X"}])
        assert ytm_bridge._is_clean_edit_title("Song XYZ (Clean)") is True
        assert ytm_bridge._is_clean_edit_title("Song XYZ (Official Audio)") is False
        assert ytm_bridge._has_explicit_flag({"badges": [{"icon": {"iconType": "MUSIC_EXPLICIT_BADGE"}}]}) is True

        ping = call(proc, 1, "ping", {})
        assert ping.get("ok") is True
        print("ping:", ping)

        auth = call(proc, 2, "auth_status", {})
        assert "authenticated" in auth and "ytmusicapi_version" in auth
        print("auth_status:", auth["mode"], auth["ytmusicapi_version"], auth["ytdlp_version"])

        home = call(proc, 3, "get_home", {"limit": 6})
        assert isinstance(home, list) and len(home) > 0, "Expected non-empty home shelves"
        print("get_home shelves:", len(home))

        explore = call(proc, 4, "get_explore", {"country": "ZZ"})
        assert "mood_groups" in explore and len(explore["mood_groups"]) > 0
        print("get_explore mood_groups:", len(explore["mood_groups"]))

        suggestions = call(proc, 5, "get_search_suggestions", {"query": "daft"})
        assert isinstance(suggestions, list) and len(suggestions) > 0
        print("get_search_suggestions:", len(suggestions))

        search = call(proc, 6, "search", {"query": "Daft Punk Discovery"})
        assert len(search.get("tracks", [])) > 0 or len(search.get("albums", [])) > 0
        print(
            "search counts:",
            {k: len(search.get(k, [])) for k in ("tracks", "albums", "artists", "playlists")},
        )

        # Verify album + artist + watch playlist + lyrics round-trips
        if search.get("albums"):
            alb_id = search["albums"][0]["id"]
            alb = call(proc, 7, "get_album", {"browse_id": alb_id})
            assert alb.get("title") and len(alb.get("tracks", [])) > 0
            print("get_album:", alb["title"], "tracks:", len(alb["tracks"]))

        if search.get("artists"):
            art_id = search["artists"][0]["id"]
            art = call(proc, 8, "get_artist", {"channel_id": art_id})
            assert art.get("name")
            print("get_artist:", art["name"], "top_songs:", len(art.get("top_songs", [])))

        if search.get("tracks"):
            vid = search["tracks"][0]["video_id"]
            thumb = search["tracks"][0].get("thumbnail_url") or ""
            print("sample track thumb:", thumb)
            assert "=w1080-h1080" in thumb or "maxresdefault" in thumb or "sddefault" in thumb or thumb.startswith("https://")
            watch = call(proc, 9, "get_watch_playlist", {"video_id": vid})
            assert len(watch.get("tracks", [])) > 0
            watch_thumbs = sum(1 for t in watch["tracks"] if t.get("thumbnail_url"))
            print("get_watch_playlist tracks:", len(watch["tracks"]), "with thumbnails:", watch_thumbs, "lyrics_id:", watch.get("lyrics_id"))
            assert watch_thumbs >= min(5, len(watch["tracks"])), "Expected watch playlist tracks to include thumbnails"
            if watch.get("lyrics_id"):
                lyr = call(proc, 10, "get_lyrics", {"lyrics_id": watch["lyrics_id"]})
                assert len(lyr.get("lines", [])) > 0, f"Expected lyrics lines for {watch['lyrics_id']}"
                print("get_lyrics lines:", len(lyr["lines"]), "timed:", lyr["has_timestamps"])

            if not skip_audio:
                import tempfile
                fetched = call(
                    proc,
                    11,
                    "fetch_audio",
                    {"video_id": vid, "quality": "best", "dest_dir": tempfile.gettempdir()},
                )
                lp = fetched.get("local_path")
                assert lp and Path(lp).exists() and Path(lp).stat().st_size > 4096
                print("fetch_audio:", fetched.get("ext"), Path(lp).stat().st_size, "bytes")
                Path(lp).unlink(missing_ok=True)
            else:
                print("fetch_audio: skipped (--skip-audio)")

        print("ALL SIDECAR CHECKS PASSED")
        return 0
    finally:
        if proc.stdin:
            proc.stdin.close()
        proc.terminate()
        proc.wait(timeout=5)


if __name__ == "__main__":
    sys.exit(main())
