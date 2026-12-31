---
description: Local project-specific rules for Resona (keep docs synced with feature changes and maintain brand/UX consistency)
---

# Resona — Local Project Rules

## 1. Keep Documentation & Tests in Sync With Every Feature Change
Whenever you **add, change, or remove** a feature, setting, build command, dependency, platform target, or architectural component in Resona:
- Automatically update [README.md](README.md) so feature lists, downloads, architecture diagrams, repository layout, and build commands stay accurate.
- Update [CHANGELOG.md](CHANGELOG.md) under the active unreleased section or target platform version.
- Update [CONTRIBUTING.md](CONTRIBUTING.md) or `.github/` templates whenever branch workflow, verification commands, or PR checklists change.
- **Keep tests updated:** Add or update unit/integration tests alongside feature changes and bug fixes, and periodically audit and expand coverage across Python (`sidecar/test_bridge.py`, `.github/scripts/prepare_release.py`), Rust (`cargo test`), and Android (`./gradlew testDebugUnitTest`) so the test-gated CI/CD pipeline catches regressions before any release build runs.
- Do not leave outdated references to removed features or deprecated branding (`PulseMusic`) in documentation or user-facing UI.

## 2. Branding & Repository Conventions
- Refer to the project strictly as **Resona** in `README.md`, documentation, and user-facing UI — never use `PulseMusic`.
- **Branches:** ALWAYS push active development strictly to **`dev`**. **NEVER merge or push to `main`** unless the user explicitly instructs you to merge/release to `main` in that turn. Pushes to `dev` do **not** run CI/CD (test and build `dev` locally). Merging to `main` triggers the automated test-gated GitHub Actions release pipeline (`.github/workflows/release.yml`).
- **Pull Requests (`dev` → `main`):** After pushing changes to `dev`:
  - Check for an existing open PR from `dev` to `main`.
  - **If an open PR already exists (unmerged):** Update that PR's title and body with the latest cumulative commits, summary, changes, and verification results.
  - **If no open PR exists (already merged or closed):** Open a new PR from `dev` to `main` with a proper Conventional Commit title, structured summary, commits list, verification results, and next-release preview.
  - Never merge the PR unless explicitly asked.
- **Conventional Commits (drives auto-versioning & release notes):** Always use Conventional Commit prefixes when committing (`feat:` / `feat(scope):` → minor bump, `fix:` / `perf:` / `refactor:` / `remove:` / `docs:` / `chore:` / `ci:` / `test:` → patch bump, `feat!:` / `fix!:` or `BREAKING CHANGE:` in commit body → major bump).
- **CI/CD Status:** Unified into a single workflow — **CI & Release Pipeline** (`.github/workflows/release.yml`) — active on `main` (runs all 3 test suites once on PRs and merges; only builds/publishes releases on `main` pushes/dispatches when all tests pass).
- **No Debug or Log Lines:** STRICTLY NEVER commit or push temporary diagnostic logs, verbose debug logging, or print statements (`Log.d`/`Log.w`/`Log.v`, `println!`, `eprintln!`, `dbg!`, `print()`, etc.) added during troubleshooting. Always remove them and inspect `git diff` before committing.
- **Secrets & Artifacts:** Never commit `android/keystore/`, `android/keystore.properties`, `android/local.properties`, `.venv/`, `target/`, `build/`, `dist/`, `installer/payload.pmpak`, `.exe`, or `.apk` files.

## 3. Core Resona UX & Platform Invariants
- Keep library sync strictly on-device (no mandatory login/OAuth, no `@handle` strings) with `.json` backup export/import.
- Never display play counts, view counts, subscriber counts, monthly listener stats, upstream service names, or codec/bitrate badges in user-facing UI.
- Hide queue buttons on the currently active playing row, make every credited co-artist individually clickable, clear search input on reopen (preserving recent searches), lock Now Playing transport controls vertically while lyrics load/miss, and auto-fetch ~15 recommendations when pressing **Next** at the end of the queue.
- Keep all Android SDK/AVD artifacts on `D:\Android`.
