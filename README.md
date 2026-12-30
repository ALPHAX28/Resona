<div align="center">

<img src="assets/logo.png" alt="Resona Logo" width="112" />

# Resona

**A fast, frosted-glass music player for Windows Desktop and Android.**  
On-device library & playlists · Smart infinite queue · Synced lyrics · 5-band Equalizer · Sleep Timer · JSON backup & restore.

<p>
  <a href="https://github.com/ALPHAX28/Resona/actions/workflows/ci.yml?query=branch%3Amain"><img alt="Tests (main)" src="https://github.com/ALPHAX28/Resona/actions/workflows/ci.yml/badge.svg?branch=main" /></a>
  <a href="https://github.com/ALPHAX28/Resona/actions/workflows/release.yml?query=branch%3Amain"><img alt="Release Build" src="https://github.com/ALPHAX28/Resona/actions/workflows/release.yml/badge.svg?branch=main" /></a>
  <a href="https://github.com/ALPHAX28/Resona/releases"><img alt="Releases" src="https://img.shields.io/github/v/release/ALPHAX28/Resona?style=flat-square&color=16E69D" /></a>
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20Android-0A0F1A?style=flat-square" />
  <img alt="Desktop Stack" src="https://img.shields.io/badge/desktop-Rust%20%2B%20GPUI%20Kit-DEA584?style=flat-square" />
  <img alt="Android Stack" src="https://img.shields.io/badge/android-Kotlin%20%2B%20Jetpack%20Compose-7F52FF?style=flat-square" />
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" /></a>
</p>

<p>
  <a href="#downloads">Downloads</a> ·
  <a href="#features">Features</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#building-from-source">Build</a> ·
  <a href="#branching--contributing">Contributing</a>
</p>

</div>

---

## Downloads

Pre-built binaries are published on the [GitHub Releases](https://github.com/ALPHAX28/Resona/releases) page:

| Platform | Artifact | Version | Requirements |
| :--- | :--- | :--- | :--- |
| **Windows Desktop** | `Resona-Setup-v0.1.0.exe` | `desktop-v0.1.0` | Windows 10/11 (x64). Includes isolated portable Python runtime — no separate Python install needed. |
| **Android** | `Resona-v1.0.0-release.apk` | `android-v1.0.0` | Android 8.0+ (`minSdk 26`, `targetSdk 36`). Signed R8-minified release APK. |

---

## Features

### Shared Experience Across Desktop & Android
- **Release-Only Auto-Updates:** Built-in **`Auto-Update`** toggle in Settings (disabled automatically on dev/debug builds) with GitHub Releases semver checks, strict HTTPS host allowlisting, optional `SHA256SUMS.txt` verification, download progress notifications, and playback-safe install prompts.
- **Zero-Barrier On-Device Library & Offline Downloads:** Automatic local persistence for playlists, likes, saved albums, followed artists, saved podcasts, and unified listening history — no login wall required. Save individual tracks or entire albums permanently inside **`Library → Downloads`** (with notification progress bars and completion toasts, isolated from the 10-day auto-evicting playback cache).
- **Unified Cross-Platform Backups:** Export and import a single `resona-backup` v2 `.json` file across Windows Desktop and Android (preserving playlists, likes, history, `Allow Explicit Content`, taste/recommendation weights, and platform-specific extras) with backward compatibility for legacy v1 backups and a 25 MB import size cap.
- **Smart Infinite Queue & Explicit Filtering:** Learns from tracks listened to past 5 seconds, prioritizes seed artists, shared albums, and official audio tracks, penalizes quick skips, spaces artists for variety, and hides explicit tracks across search and radio when **`Allow Explicit Content`** is toggled off (showing `E` badges when enabled).
- **Daily Spotlight & Dedicated Mood Pages:** High-resolution Spotlight carousel rotates daily, and mood chips open full-fledged mood pages (`Energize`, `Relax`, `Workout`, `Focus`, etc.) with `Play All`, `Shuffle`, and curated shelves.
- **Multi-Source Synced Lyrics:** Timestamped line-by-line auto-scrolling lyrics with seek-on-tap and LRCLIB fallback preserving original scripts (Hindi, Bengali, Malayalam, Tamil, Arabic, Japanese, Korean, etc.). Unavailable tracks show a clean retry state without shifting player controls.
- **5-Band Equalizer & Bass Boost:** Live presets (`Flat`, `Bass Boost`, `Vocal Boost`, `Acoustic`, `Electronic`, `Late Night`), per-band gain tuning, and adjustable Bass Boost.
- **Sleep Timer:** Quick countdown presets (`5`–`90 min`) with live remaining readout and automatic playback pause on expiry.
- **Clean, Distraction-Free Catalog:** In-place co-artist switching inside the Song **Details** view (with a **Profile** button to open the selected artist's page), full artist discographies (`Top Songs`, `Albums`, `Singles & EPs`), fresh search input on reopen (capping recent searches at `6`), expressive language script glyphs on Discover genre cards, and zero clutter from play/view/audience/subscriber counts.
- **Adaptive Appearance:** `Dark`, `Light`, and `System` theme modes paired with dynamic accent tinting extracted from current album artwork.

### Windows Desktop (`src/` + `sidecar/` + `installer/`)
- Native frosted/acrylic GPUI Kit (`0.11.0`) interface with borderless custom title bar, floating navigation/search hub (`Ctrl+K`), `Alt+Left` / `Alt+Right` history navigation, and `Esc` overlay dismissal.
- Progressive HTTP Range audio streaming with disk caching via `rodio` + `symphonia` and real-time biquad EQ DSP (`60Hz`, `230Hz`, `910Hz`, `3.6kHz`, `14kHz` + `85Hz` low-shelf Bass Boost + soft limiter).
- Windows System Media Transport Controls (SMTC) & hardware media key integration via `souvlaki`.
- Slide-over Up Next / Lyrics / Related drawer and centered Equalizer, Sleep Timer, and Song & Artist Details modals.
- Custom dark-glass GPUI Windows installer & uninstaller (`installer/`) supporting fresh install, same-version reinstall/remove, upgrade, downgrade detection, and optional cache removal.

### Android (`android/`)
- Standalone mobile & tablet-adaptive Jetpack Compose UI with `FloatingBottomDock`, animated `MiniPlayerPill`, and `TabletNavigationRail`.
- Foreground `MediaSessionService` powered by Media3 ExoPlayer with `SimpleCache`, persistent slow-network backoff recovery via `ConnectivityManager`, and custom branded media notification controls.
- Hardware Android `Equalizer` + `BassBoost` DSP integration.
- Pure Kotlin catalog/search/stream client (`InnerTubeClient`) prioritizing official songs over videos and keeping individual artist navigation IDs intact.
- Pixel-locked Now Playing transport layout (`[Player | Lyrics | Queue]`) so controls never jump while lyrics load or when lyrics are unavailable, plus a unified Song & Artist **Details** modal sheet.

---

## Architecture

```mermaid
flowchart LR
    subgraph Desktop["Windows Desktop (src/, sidecar/, installer/)"]
        GPUI["Rust + GPUI Kit UI\n(src/ui, src/app_state.rs)"]
        Audio["rodio + symphonia\nBiquad EQ DSP\n(src/services/audio_engine.rs)"]
        HTTP["20-Worker Priority\nImage Client\n(http_client_impl.rs)"]
        Sidecar["Python JSON-RPC Sidecar\n(sidecar/ytm_bridge.py)"]
        Setup["GPUI Installer & Uninstaller\n(installer/)"]
        GPUI --> Audio
        GPUI --> HTTP
        GPUI --> Sidecar
        Setup -. packages .-> GPUI
        Setup -. packages .-> Sidecar
    end

    subgraph Android["Android (android/)"]
        Compose["Jetpack Compose UI\n(ui/screens, ui/components)"]
        VM["ResonaViewModel &\nResonaCore"]
        Media3["Media3 ExoPlayer +\nHardware EQ/BassBoost"]
        Client["Pure Kotlin InnerTube +\nLRCLIB Client"]
        Store["LocalLibraryRepository\n(resona_config.json)"]
        Compose --> VM
        VM --> Media3
        VM --> Client
        VM --> Store
    end
```

### Repository Structure

```text
Resona/
├── assets/                   # Shared brand artwork (logo.png, resona.ico)
├── src/                      # Windows Desktop app (Rust + GPUI Kit)
│   ├── main.rs               # Window setup, keybindings & layered overlays
│   ├── app_state.rs          # Central state, poll loop, lyrics fallback, backups
│   ├── models/               # Catalog & settings models, stats stripping
│   ├── services/             # Audio DSP, 10-day TTL cache, offline downloads, IPC, SMTC
│   └── ui/                   # Title bar, player bar, drawer, modals & pages
├── sidecar/                  # Python JSON-RPC bridge (ytmusicapi + yt-dlp)
├── installer/                # Custom GPUI Windows setup, uninstaller & packer
├── android/                  # Standalone Kotlin + Jetpack Compose Android app
│   └── app/src/main/kotlin/com/resona/music/
│       ├── data/             # InnerTube client, local JSON store, NetworkMonitor
│       ├── model/            # Catalog, settings & playback state models
│       ├── player/           # PlaybackController, ResonaDownloads & ResonaPlaybackService
│       ├── ui/               # Theme, components, screens & modal sheets
│       └── viewmodel/        # ResonaViewModel
├── build.rs                  # Windows executable icon resource embedding
├── build_installer.ps1       # Automated Desktop + portable Python installer builder
├── CHANGELOG.md              # Release history for Desktop & Android
├── CONTRIBUTING.md           # Branch workflow, build & PR guidelines
└── LICENSE                   # MIT License
```

---

## Building From Source

### Prerequisites
- **Desktop:** Rust stable toolchain (Edition 2024), Python 3.11+ (tested with `3.14` in `.venv`), Windows 10/11 SDK.
- **Android:** JDK 17+, Android SDK (`compileSdk 36`, `minSdk 26`).

### 1. Desktop App & Sidecar
```powershell
# Setup Python sidecar virtual environment
python -m venv .venv
.\.venv\Scripts\pip install -r sidecar\requirements.txt

# Verify sidecar RPC handlers
python sidecar\test_bridge.py

# Run Rust unit tests & build release executable
cargo test
cargo build --release
```

### 2. Windows Setup Installer
```powershell
.\build_installer.ps1
# Output: dist\Resona-Setup-v0.1.0.exe
```

### 3. Android App
Create `android/keystore.properties` (excluded from Git) for release signing, or build a debug APK with `assembleDebug`:
```powershell
cd android
.\gradlew.bat testDebugUnitTest assembleRelease --no-daemon --console=plain
# Output: android\app\build\outputs\apk\release\Resona-v1.0.0-release.apk
```

---

## Branching & Contributing

- **`main`** — Release branch. Merging into `main` automatically runs [`.github/workflows/release.yml`](.github/workflows/release.yml) to compute the next SemVer tag (`vX.Y.Z`), run tests, build the Windows installer and signed Android APK (once signing secrets are configured), generate categorized release notes with `SHA256SUMS.txt`, and publish a GitHub Release.
- **`dev`** — Active day-to-day development branch. Push all active changes and open pull requests against `dev`.

### Automated Releases & Signing Secrets
Every merge to `main` bumps the version from Conventional Commits (`!:` / `BREAKING CHANGE` → major, `feat:` → minor, everything else → patch; starting at `v1.0.0`), or you can trigger **Actions → Release Pipeline → Run workflow** with an explicit `version_override`.

To enable automated signed Android APK publishing on GitHub Releases, add these repository secrets under **Settings → Secrets and variables → Actions**:
- `ANDROID_KEYSTORE_BASE64` — Base64-encoded contents of your release `.jks` / `.keystore` file
- `ANDROID_KEYSTORE_PASSWORD`
- `ANDROID_KEY_ALIAS`
- `ANDROID_KEY_PASSWORD`

See [CONTRIBUTING.md](CONTRIBUTING.md) for local verification checks and PR guidelines.

---

## Disclaimer & License

Resona is an independent open-source media player client. It is not affiliated with, endorsed by, or sponsored by Google LLC or YouTube. Streaming availability depends on upstream public endpoints and your network.

Distributed under the **MIT License**. See [LICENSE](LICENSE) for details.
