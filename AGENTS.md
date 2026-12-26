# AGENTS.md — Ansuz (ᚨ) Engineering & Release Guidelines

This file defines mandatory conventions for agents and contributors working on **Ansuz (ᚨ)** (`github.com/stagefright5/ansuz`).

## 1. Architecture & Non-Negotiable Constraints
- **Target platform:** macOS-only GPU-rendered Rust desktop app (`minimum macOS 14.0`).
- **UI framework:** Uses [`anomalyco/rune`](https://github.com/anomalyco/rune) pinned by git commit SHA in `Cargo.toml` — **never** switch to a local checkout path dependency.
- **Native macOS libVLC 4.0 video & audio pipeline:**
  - Interactive macOS runs MUST host a real AppKit `NSView` beneath Rune's transparent Metal canvas via `El::native_view_under(&s.video_native_view)` + `.inert()` + `App::transparent(true)` + `libvlc_media_player_set_nsobject`, keeping VideoToolbox hardware decoding, `AVSampleBufferDisplayLayer` (native HDR/EDR), and `avsamplebuffer` (`AVSampleBufferAudioRenderer`, Spatial Audio) intact.
  - Never place `.clip_soft`, `.rotate`, or `.scale_xy` on an ancestor of `El::native_view_under`.
  - Headless unit tests and `--snap` renders use the `NativeSurface` / `vmem` fallback automatically.
- **Self-contained bundle:** `Ansuz.app` bundles `libvlc.dylib`, `libvlccore.dylib`, plugins (`plugins.dat` timestamps preserved), and Dark/Light `.icns` icons via `./scripts/stage-vlc.sh` and `./scripts/bundle-mac.sh`.

## 2. Command Palette Contract (`⌘⇧P`)
- **Every user-facing action and setting MUST be triggerable from the Command Palette** (`src/palette.rs`, `src/ui/command_palette.rs`).
- Whenever adding a new button, menu item, toggle, dialog, keyboard shortcut, inspector control, or persisted setting:
  1. Add it to `PaletteNodeId` / `PaletteAction` / `children_for_node` / `execute_palette_action` in `src/palette.rs`.
  2. Support both **multi-level drill-down** (e.g. `Subtitle › Color › Silver`, `Audio › Audio Track › 2`) and **direct root search** (including `>` / `/` path tokens).
  3. Keep `⌘⇧P` active across **all** views, screens, and modals (mounted topmost in `src/ui/mod.rs` with `.modal(true, ...)` focus trapping).
  4. Add or extend headless runtime tests in `src/main.rs` verifying the new action through the Command Palette.

## 3. Icons & Visual Verification
- Icons are generated deterministically by `./scripts/generate-icons.py` (Dark & Light flat 2D macOS squircles, `.rgba` previews, and `.icns`), mirrored by matching SVG vectors in `src/icons.rs`.
- Never hardcode personal filesystem paths (e.g. `/Users/...`) in committed scripts or source files.
- After UI or icon changes, visually verify Retina snapshots (`--snap`) and ensure `cargo test` passes with **0 warnings**.

## 4. Git Identity & Commit Hygiene
- Always commit under the repository's GitHub identity (never a work email):
  ```sh
  git config --local user.name "stagefright5"
  git config --local user.email "15051871+stagefright5@users.noreply.github.com"
  ```
- Keep `CHANGELOG.md` updated following [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [SemVer](https://semver.org/), referencing every notable change with its **12-character commit hash** linked to `https://github.com/stagefright5/ansuz/commit/<12-char-hash>`.

## 5. GitHub Releases Workflow (`gh release`)
Every versioned release (`vX.Y.Z`) MUST follow this end-to-end release procedure:
1. **Bump version:** Update `version = "X.Y.Z"` in `Cargo.toml` (and let `cargo test` update `Cargo.lock`).
2. **Verify quality gates:**
   ```sh
   cargo test
   ./scripts/bundle-mac.sh
   codesign --verify --deep --strict "target/bundle/Ansuz.app"
   ```
3. **Commit release changes** and capture the 12-char commit hash (`git rev-parse --short=12 HEAD`).
4. **Finalize `CHANGELOG.md`:** Move `[Unreleased]` entries under `## [X.Y.Z] - YYYY-MM-DD` with 12-char commit hash links, update the comparison links at the bottom of `CHANGELOG.md`, and commit `docs: update CHANGELOG.md for vX.Y.Z`.
5. **Tag & push:**
   ```sh
   git tag -a vX.Y.Z -m "Ansuz (ᚨ) vX.Y.Z"
   git push origin main
   git push origin vX.Y.Z
   ```
6. **Package macOS bundle archive & publish GitHub Release:**
   ```sh
   ditto -c -k --sequesterRsrc --keepParent "target/bundle/Ansuz.app" "target/bundle/Ansuz-vX.Y.Z-macos-arm64.zip"
   shasum -a 256 "target/bundle/Ansuz-vX.Y.Z-macos-arm64.zip" > "target/bundle/Ansuz-vX.Y.Z-macos-arm64.zip.sha256"
   gh release create vX.Y.Z \
     "target/bundle/Ansuz-vX.Y.Z-macos-arm64.zip" \
     "target/bundle/Ansuz-vX.Y.Z-macos-arm64.zip.sha256" \
     --title "Ansuz (ᚨ) vX.Y.Z" \
     --notes "<release notes matching CHANGELOG.md including 12-char commit hashes>"
   ```
   *(For historical tags without a prebuilt archive, publish the GitHub Release with `gh release create vX.Y.Z --title "Ansuz (ᚨ) vX.Y.Z" --notes "..."` directly from the tag.)*
