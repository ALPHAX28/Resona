# Changelog

All notable changes to **Resona Desktop** and **Resona Android** are documented in this file.

## Unreleased

### Added
- **Unified Cross-Platform Backups (`resona-backup` v2):** Shared `.json` backup envelope across Windows Desktop and Android covering library collections, playlists (normalized millisecond timestamps), settings (including `allow_explicit`), and taste/recommendation weights, while keeping platform-specific extras non-destructively scoped. Both platforms continue importing legacy Desktop v1 backups, raw Desktop `config.json`, and legacy Android raw camelCase saves.
- **Release-Only Auto-Updater (Android & Desktop):** Added an **`Auto-Update`** toggle and current version readout (`vX.Y.Z`) in Settings (inert on dev/debug builds so local builds never fetch `main` releases). Release builds check GitHub Releases securely (`https://` allowlist + optional `SHA256SUMS.txt` verification), show live download progress notifications, prompt before interrupting active playback, and keep downloaded updates ready in Settings if deferred.
- **Scrollable Pill Edge-Fade Masks (Android):** Added reusable `Modifier.horizontalEdgeFade` with offscreen `DstIn` alpha gradients on `SegmentedGlassTabs` (Library, Search, Discover, Settings), Home vibe chips, Search suggestions, and Equalizer presets so scrolled labels fade smoothly instead of clipping harshly against rounded borders.
- **Vibrant Home Categories & Varied Grid Layouts:** Added **`Explore by Vibe`** gradient bento grids, **Mosaic Bento** featured+grid layouts, **Widescreen Showcase** landscape cards, **Tall Editorial** cards, and **Popular Artists** circles on Home, backed by 6 parallel curated fallback shelves (`Cozy Acoustic`, `Bollywood Essentials`, `Late Night Chill`, `Workout Energy`, `Throwback Classics`, `Popular Artists`) on both Android and Desktop so the feed stays rich even when unauthenticated.
- **Redesigned Explicit `E` Badge:** Replaced the bulky inline title box with a crisp `14×14` Spotify/Apple Music-style square `E` badge placed cleanly at the start of the subtitle row on both Android and Desktop, giving track titles full unobstructed width.
- **Settings Version Footer:** Moved the current version readout (`Resona · vX.Y.Z`) cleanly below Storage & Cache at the bottom of Settings on both Android and Desktop.
- **Download Progress Notifications & Album Downloads:** Added determinate notification-panel progress bars (`MB / MB`, `%`, and `Track X/Y`) for single-track and full-album downloads on Android (`resona_downloads` channel) plus native Windows notifications + in-app toasts and **`Download Album`** buttons on both platforms.
- **Explicit Track Deduplication:** Propagated explicit flags across duplicate uploads sharing the same normalized title + primary artist (preserving `(Clean)` / `(Radio Edit)` variants), collapsed unmarked video/duplicate copies into the single official song entry, and blocked all matching copies when `Allow Explicit Content` is off.
- **Reordered Home Feed & Varied Layouts:** Placed **`Trending`** directly beneath Song Mixes / Quick Picks (in a ranked layout), followed by **`Spotlight`**, **`New albums & singles`**, and 5–6+ editorial shelves using varied layouts (2-row compact mix cards, tall overlay cards, artist circles, and square carousels).
- **Permanent Offline Downloads (Desktop & Android):** Single-song download/remove actions stored separately from the auto-cache (`filesDir/downloads/` on Android; `%APPDATA%\Resona\downloads\` on Desktop) with chunked byte-range fetching, offline artwork caching, a dedicated **`Library → Downloads`** tab (`Play All`, `Shuffle`, `Clear`), and a **`Downloads`** row under Settings → Storage.
- **10-Day Auto-Cache TTL & Offline Playback Fallback:** Tracks listened to for 5+ seconds are automatically cached and tracked with last-played timestamps; non-downloaded cached audio unplayed for more than 10 days is evicted on startup while playback seamlessly falls back to local downloads and cached streams offline.
- **Explicit Content Toggle & `E` Badges:** Added **`Allow Explicit Content`** in Settings on both platforms (synced in `resona-backup` v2), crisp `E` badges beside explicit tracks, and filtering across Search and recommendations when disabled.
- **Daily-Rotating High-Res Spotlight & Richer Home:** Upgraded Spotlight artwork to high resolution with daily date-seeded rotation and expanded Home discovery shelves with cleaner carousel headers.
- **Dedicated Mood/Vibe Pages & Full Artist Discographies:** Mood chips open full-fledged Mood pages instead of Search; Artist pages fetch fuller `Top Songs`, separated `Albums` and `Singles & EPs` carousels, and complete album tracklists when browse responses truncate.
- **Security Hardening:** Added strict `video_id` path-traversal validation, `https://`-only URL checks (rejecting CRLF injection), atomic `.tmp` + rename writes, 25 MB backup import size caps, 150 MB audio / 10 MB artwork download limits, and `allowBackup="false"` / `usesCleartextTraffic="false"` in `AndroidManifest.xml`.
- **Automated Release Pipeline (`.github/workflows/release.yml`) & CI Tests (`.github/workflows/ci.yml`):** Full test-first CI suite (Python sidecar/release script, Rust Desktop, and Kotlin Android) runs on `main` pushes/PRs and manual dispatch (`dev` builds/tests run locally). Merging to `main` strictly gates release builds behind all three test suites passing before auto-versioning (`vX.Y.Z`), building the Windows installer (with dynamic `RESONA_VERSION` stamping) and signed Android APK (when signing secrets are configured), generating categorized release notes + `SHA256SUMS.txt`, and publishing a GitHub Release.
- **README Status Badges:** Added live GitHub Actions badges for CI tests (`main`) and Release Build status (`main`).
- **Strict Branch Guardrail:** Updated `AGENTS.md` and `CONTRIBUTING.md` so day-to-day pushes go strictly to `dev` and never merge to `main` unless explicitly requested.

### Changed
- **Single Unified CI & Release Pipeline:** Merged `ci.yml` into `.github/workflows/release.yml` (`CI & Release Pipeline`) so merges to `main` run tests once before building and publishing releases, and pull requests run tests only. Added `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_DEV_DEBUG=0`, single-pass `cargo test --release` + installer packaging on `windows-latest`, and trimmed unused `image` codecs (`png`, `jpeg`, `webp`, `gif`, `ico`) to speed up Rust CI and local builds. Fixed cross-platform Python resolution in `sidecar/test_bridge.py` (`--skip-audio` on CI runners) and Android SDK setup (`android-36` / `build-tools;36.0.0`).
- **README Private-Repo Badges & Evergreen Downloads Table:** Replaced the public Shields release badge (which fails on private repos) with a direct GitHub Releases link badge and generalized the `Downloads` table to `Latest release` (`vX.Y.Z`).
- **Direct Playback for Single Releases (Android & Desktop):** Tapping any `Single` card (or any 1-track release such as a single mashup) now resolves and plays the song directly with an auto-generated radio queue instead of opening a 1-song album page; multi-track EPs and Albums still open their full release pages. Android `Single` cards also display a subtle corner play badge.
- **In-Place Artist Switching in Song Details:** Tapping co-artist pills inside the Song **Details** sheet/modal updates the `About Artist` preview inline; tapping **Profile** opens that artist's full page.
- **Smarter Recommendation Engine:** Upgraded ranking with seed artist/co-artist affinity, shared album bonus, title keyword overlap, official-music priority, explicit filtering, and stronger artist diversity spacing.
- **Unified Listening History & Copy Cleanup:** Unified `Listening History` and `Library → Recently Played`, capped recent searches at `6`, removed the broken `System Audio Panel` button from the Android Equalizer sheet, removed the `Persistent Slow-Network Retry` toggle (always enabled), shortened `"Reconnecting stream & artwork..."` to `"Reconnecting"`, removed codec label `(M4A/AAC)` from `Best Audio`, and removed vague parenthetical copy app-wide.

### Fixed
- **Single / Album Release Pages & Missing Artist Metadata (Android, Desktop & Sidecar):** Fixed Android `InnerTubeClient.fetchAlbum` ignoring `straplineTextOne` (release artists), `secondSubtitle` (compact duration), `albumType`, and `fixedColumns[0]` track duration, eliminating duplicate years (`Single • 2026 · 2026`) and placeholder `"Artist"` track subtitles on singles and albums; backfilled header artists onto album/single tracks in both Android and sidecar; normalized bare year subtitles on Artist `Albums` cards to `"Album · YYYY"`; streamlined `AlbumScreen` and Desktop `album.rs` to omit the redundant `"Single"` badge on 1-track releases and artist pill clutter on Android's hero card while keeping `EP` / `ALBUM` badges on multi-track releases, singular `"1 song"` counts, hidden `Shuffle`/track index on 1-song releases, and adaptive `Download` / `Download EP` / `Download Album` labels.
- **Song Details `About Artist` Bio Visibility & Co-Artist Lookup (Android & Desktop):** Configured Android's bottom sheet to expand past half-height (`skipPartiallyExpanded = true`) so `About Artist` bios aren't clipped off-screen, cleared stale previews while switching co-artists (with a compact loading spinner and clear `"No bio available for this artist."` fallback when upstream has no bio), added `musicDescriptionShelfRenderer` and `musicVisualHeaderRenderer` thumbnail fallbacks in `InnerTubeClient.fetchArtist`, and matched exact artist names when resolving co-artists without a channel ID on both Android and Desktop.
- **Android Stream Resolution (`visitorData` Rotation & IPv6-First DNS):** Cleared and rotated poisoned `visitorData` sessions up to 3x on `403` probe failures (e.g. experiment-gated range rejections past 1 MB) and `LOGIN_REQUIRED`, added `sw.js_data` fallback for `visitorData`, used a single deep range probe for faster startup, and preferred IPv6 DNS results on dual-stack networks.
- **Android Carousel Header Parsing & Ranged Download Speed:** Fixed `digStr(..., "runs", 0, "text")` when parsing artist/shelf carousel headers (restoring `Albums` / `Singles & EPs` browse fetching and non-duplicate Home shelf titles) and switched `ResonaDownloads` to 1 MB byte-range chunks to avoid un-ranged stream throttling.
- **Complete Stats Scrubbing:** Extended play/view/listener/subscriber scrubbing across Desktop, Android, and sidecar to also strip `monthly audience` and `audience` labels (e.g. on `Fans Also Like` cards).

---

## Desktop — `desktop-v0.1.0`

### Added
- Native Windows frosted/acrylic UI built with Rust (`edition = "2024"`) and `gpui-kit 0.11.0`, custom borderless title bar, floating navigation/search hub (`Ctrl+K`), `Alt+Left`/`Alt+Right` navigation, and Windows SMTC integration.
- Real-time 5-band biquad Equalizer (`60Hz`, `230Hz`, `910Hz`, `3.6kHz`, `14kHz`) + `85Hz` low-shelf Bass Boost DSP with 6 presets and soft limiter.
- Sleep Timer modal (`5`–`90 min`) with live countdown and automatic playback pause.
- `Dark`, `Light`, and `System` theme modes synced dynamically with Windows appearance.
- Native `.json` Backup Export and Import for playlists, likes, history, theme, and EQ settings.
- Unified **Details** modal displaying track metadata, clickable album link, clickable co-artist pills, and inline artist biography.
- LRCLIB synced/plain lyrics fallback and **Try Again** retry controls on empty lyrics states.
- Automatic `Recently Played` tracking (>= 5s listens) and smart infinite queue expansion on near-end, scroll-to-bottom, and pressing **Next** on the last track.
- Expressive language script glyphs / monograms on Discover genre cards.
- Custom dark-glass GPUI Windows installer & uninstaller (`Resona-Setup-v0.1.0.exe`) bundling an isolated portable Python runtime with upgrade/downgrade/same-version detection.

### Changed & Fixed
- Scrubbed play, view, listener, and subscriber counts across the Python sidecar, Rust models, track rows, and artist pages.
- Made every credited co-artist individually clickable across track rows and Now Playing.
- Hid queue buttons on the currently active playing track row and added queued state toggle indicators.
- Cleared previous search queries on Search reopen while retaining recent searches.
- Removed the `"Trending Releases"` video shelf from Discover.
- Updated `build_installer.ps1` so rebuilding the Windows installer preserves Android APKs inside `dist/`.

---

## Android — `android-v1.0.0`

### Added
- Standalone mobile & tablet-adaptive Jetpack Compose app (`com.resona.music`) with floating dock navigation, animated Mini Player pill, and tablet rail.
- Foreground `MediaSessionService` with Media3 ExoPlayer, `SimpleCache`, dynamic stream headers, persistent slow-network backoff recovery, and custom branded media notification controls.
- Hardware Android 5-band `Equalizer` + `BassBoost` DSP modal and Sleep Timer drawer.
- Pure Kotlin InnerTube client prioritizing official songs over videos, plus LRCLIB synced lyrics fallback preserving native scripts.
- On-device `LocalLibraryRepository` with SAF `.json` backup export and import.
- Unified **Details** modal sheet with clickable multi-artist pills, album shortcut, playlist action, and artist bio.
- Expressive language script glyphs on Discover genre cards.

### Changed & Fixed
- Migrated legacy persisted `"Listener"` display names and legacy handles automatically to `"My Profile"` and `""`.
- Locked Now Playing transport controls and scrubber vertically so they never jump while lyrics load or when lyrics are unavailable.
- Replaced stuck lyrics lookup states with `"No lyrics available"` and a **Try Again** button.
- Removed duplicate `Info` tab from Player top segmented controls (`[Player | Lyrics | Queue]`).
- Scrubbed play/view counts everywhere and fixed multi-artist subtitle parsing (`•` and `·`) so 2nd/3rd co-artists open their own profiles.
- Hid **Add to Queue** on the active track row and guarded queue operations against active `videoId`.
- Added artist subtitles under Home `Jump back in` cards and cleared search input on reopen.
- Auto-fetched ~15 recommendations (with artist-hits search fallback) when pressing **Next** on the last queue track.
- Removed `"Trending Music Videos"` from Discover.
