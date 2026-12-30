# Contributing to Resona

Thank you for helping improve **Resona**!

## Branch Workflow

Resona uses a two-branch model:

- **`dev`** — Active development branch for features, bug fixes, and refactors. Target all Pull Requests here.
- **`main`** — Release branch containing tested, production-ready code. Releases are tagged per platform:
  - Desktop: `desktop-vX.Y.Z` (e.g. `desktop-v0.1.0`)
  - Android: `android-vX.Y.Z` (e.g. `android-v1.0.0`)

## Product & UX Principles

When submitting changes, please keep these core design rules intact:

- **On-device privacy first:** Keep library data, playlists, history, and settings stored locally with JSON backup portability. Avoid adding mandatory logins or user `@handle` strings.
- **Clean, distraction-free UI:** Never render play counts, view counts, listener/subscriber counts, upstream service names, or codec/bitrate pills in user-facing UI.
- **Consistent playback controls:** Hide queue buttons on the currently playing track row, keep co-artists individually clickable, reset search input on reopen (preserving recent searches), and prevent vertical jumping on Now Playing controls while lyrics load.

## Local Checks Before Opening a PR

### Desktop & Sidecar
```powershell
python -m py_compile sidecar\ytm_bridge.py
python sidecar\test_bridge.py
cargo test
cargo build --release
```

### Installer (when changing `installer/` or Desktop packaging)
```powershell
.\build_installer.ps1
```

### Android
```powershell
cd android
.\gradlew.bat testDebugUnitTest assembleRelease --no-daemon --console=plain
```

## Security & Secrets

Never commit:
- `android/keystore/` or `android/keystore.properties`
- `android/local.properties`
- Local user data (`config.json`, `resona_config.json`, `.json` backups)
- Compiled binaries (`.exe`, `.apk`, `target/`, `build/`, `dist/`, `.venv/`)
