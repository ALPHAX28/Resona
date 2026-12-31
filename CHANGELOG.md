# Changelog

All notable changes to **Resona Desktop** and **Resona Android** are documented in this file.

## Unreleased

### Changed
- **Faster Windows CI & Rust Builds:** Enabled `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_DEV_DEBUG=0`, single-pass `cargo test --release` + installer packaging on `windows-latest`, and trimmed unused `image` codecs (`png`, `jpeg`, `webp`, `gif`, `ico`).
- **README Updates:** Replaced the public Shields release badge (broken on private repos) with a direct GitHub Releases badge, added direct `v1.0.0` installer/APK download links to the `Downloads` table (`Windows 10/11`, `Android 8.0+`), and automated updating those links on every new release via `publish-release` (`[skip ci]`).
- **Cleaner Release Notes:** Updated `prepare_release.py` to publish curated `## Unreleased` highlights without duplicating raw commit logs (falling back to categorized commits only when `## Unreleased` is empty).

---

## v1.0.0 — 2026-12-31

First unified release for **Resona Desktop** (Windows 10/11) and **Resona Android** (Android 8.0+).

### Highlights
- **Windows Desktop (`Resona-Setup-v1.0.0.exe`):** Native frosted/acrylic GPUI Kit (`0.11.0`) app with borderless title bar, floating navigation/search hub (`Ctrl+K`), Windows SMTC media controls, progressive HTTP Range streaming via `rodio`, 5-band biquad EQ + Bass Boost, Sleep Timer, and a custom GPUI installer/uninstaller bundling an isolated portable Python runtime.
- **Android (`Resona-v1.0.0-release.apk`):** Standalone Jetpack Compose app with floating dock & tablet rail, Media3 ExoPlayer foreground `MediaSessionService`, custom media notification controls, hardware 5-band EQ + Bass Boost, Sleep Timer, automatic slow-network recovery, and signed R8-minified builds.
- **On-Device Library, Offline Downloads & Smart Cache:** Automatic local persistence for playlists, likes, saved albums, followed artists, podcasts, and unified listening history (no login required). Download individual tracks or full albums permanently with progress notifications (separate from the 10-day auto-evicting playback cache).
- **Unified Cross-Platform Backups (`resona-backup` v2):** Shared `.json` format across Desktop and Android preserving library collections, playlists, settings (including `Allow Explicit Content`), and recommendation weights, with backward compatibility for legacy saves and a 25 MB import cap.
- **Discovery & Home Experience:** Reordered Home (`Jump back in` → `Song mixes` → ranked `Trending` → daily-rotating high-res `Spotlight` → `New albums & singles` → curated editorial/bento shelves), dedicated Mood/Vibe pages, full artist discographies (`Top Songs`, `Albums`, `Singles & EPs`), and expressive language script glyphs on Discover genre cards.
- **Playback, Lyrics & Recommendations:** Smart infinite queue (auto-fetches ~15 related songs on Next at queue end), official-music priority, explicit content toggle with deduplication and clean `14×14` subtitle `E` badges, multi-source synced lyrics preserving original scripts, and steady Now Playing controls while lyrics load.
- **Release-Only Auto-Updater & Hardening:** Built-in `Auto-Update` toggle in Settings (inert on dev/debug builds) with GitHub Releases semver checks, HTTPS allowlisting, `SHA256SUMS.txt` verification, playback-safe install prompts, strict `video_id`/URL validation, atomic writes, and `allowBackup="false"` / `usesCleartextTraffic="false"`.
- **Single Unified CI & Release Pipeline:** Streamlined `.github/workflows/release.yml` (`CI & Release Pipeline`) gating Windows installer and signed Android APK builds behind Python, Kotlin, and Rust tests, publishing releases with `SHA256SUMS.txt`.

### Key Fixes & UX Polish
- **Direct Single Playback & Release Pages:** Tapping any `Single` card (with subtle play badge) or 1-track release plays immediately with radio auto-queue instead of opening a 1-song album page; fixed missing album/single artists, duplicate years, placeholder `"Artist"` subtitles, and adaptive `Download` / `Download EP` / `Download Album` labels.
- **Song Details & Artist Bio:** Fixed Android's bottom sheet clipping `About Artist` bios, cleared stale previews while switching co-artists (with loading spinner and clean fallback), added `musicDescriptionShelfRenderer` and visual header thumbnail fallbacks, and matched exact names when resolving co-artists without a channel ID on both platforms.
- **Stream Stability & Speed:** Added `visitorData` rotation on `403`/`LOGIN_REQUIRED` probes, `sw.js_data` fallback, IPv6-first DNS preference, and 1 MB byte-range chunked downloads to avoid stream throttling.
- **Clutter-Free UI:** Removed play/view/listener/audience/subscriber stats app-wide, capped recent searches at `6`, cleared search input on reopen, added edge-fade pill masks on scrollable tabs/chips, moved the version readout below Storage & Cache in Settings, and cleaned up redundant copy and legacy branding.
