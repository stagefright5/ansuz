# Ansuz (ᚨ)

A macOS-native, GPU-rendered Rust media player built with [`anomalyco/rune`](https://github.com/anomalyco/rune) on top of a **self-contained bundled `libVLC 4.0` engine**.

Named after **Ansuz (ᚨ)** — the Elder Futhark rune of voice, sound, breath, and inspiration — bringing the craft of native macOS design and hardware-accelerated playback to VLC's battle-tested engine.

## Features
- **Native macOS HDR Video & Spatial Audio (`libVLC 4.0`):** Packages `libvlc.dylib`, `libvlccore.dylib`, 396 VLC plugins, and Lua helpers inside `Ansuz.app/Contents/Resources/vlc/`, hosting an embedded AppKit `NSView` beneath Rune's Metal canvas for direct **VideoToolbox** 10-bit hardware decode, **`AVSampleBufferDisplayLayer`** (native HDR10 / HLG / Dolby Vision / EDR), and **`AVSampleBufferAudioRenderer`** (multichannel 5.1 & Spatial Audio).
- **Minimalist Player Chrome:** Hover-only macOS top bar (traffic-light safe, folder breadcrumb, title, Compact PiP mode, fullscreen) and full-bleed bottom bar with left-aligned accent Play/Pause, **thick rectangular seek bar**, **cone-shaped 0–200% volume slider** (green → yellow → red boost), bottom-center resume banner, and shortcut-aware OSD pill.
- **Deep Drill-Down Command Palette (`⌘⇧P`):** Available everywhere across Home, Player, Compact PiP, and Settings modals with modal focus trapping, clickable breadcrumb navigation (`ᚨ Ansuz › Subtitle › Color › Silver`), numbered track quick-jump (`Audio Track › 2`), live color swatches, active badges, and direct `>` path search across every setting, track, output device, and playback action.
- **4-Tab Right Inspector:** `Subtitles` (tracks, external file load, sync delay, size scale, live freetype color/outline/background/bold styling, default language), `Audio` (scrollable tracks & live macOS output device switcher, sync delay, 10-band interactive equalizer + presets), `Video` (flip/rotate, fit/zoom, aspect ratio, crop, brightness/contrast/saturation/gamma), and `Playback` (speed, A–B loop, frame step, sleep timer, codec metadata).
- **Library & Queue Separation:** Home dashboard (*Continue Watching*, *Listen Again*, *Frequently Visited Folders*), compact in-player library sidebar, Videos/Music/Network/Playlists/Recent views with natural sorting and search, plus a separate reorderable Queue drawer.
- **Rebuilt Settings & Dynamic Dark/Light Icons:** Keyword-searchable 12-category Settings modal with inline `(i)` tooltips, plain-English subtitle auto-detection rules, Light/Dark/System theme & customizable accent color, Dock-optimized flat 2D Dark & Light Magic Rune icons with live Dock switching, dedicated Keyboard Shortcuts dialog (`⌘/`), viewport-clamped scrollable context menu, and native macOS menu bar.

## Build & Bundle

```sh
# 1. Stage VLC 4 runtime from /Applications/VLC.app (or pass --vlc-app <path>)
./scripts/stage-vlc.sh

# 2. Run unit, headless UI, and real libVLC decode tests
cargo test

# 3. Run in development
cargo run

# 4. Build self-contained signed macOS .app bundle
./scripts/bundle-mac.sh
# Output: target/bundle/Ansuz.app
```

## Headless Visual Verification

```sh
cargo build
./target/debug/ansuz --scene home-dark --size 1280x800 --scale 2 --settle --snap home.png
./target/debug/ansuz --scene player-dark --size 1280x800 --scale 2 --settle --snap player.png
./target/debug/ansuz --scene player-inspector-audio --size 1280x800 --scale 2 --settle --snap audio.png
./target/debug/ansuz --scene player-library-queue --size 1280x800 --scale 2 --settle --snap library-queue.png
./target/debug/ansuz --scene settings-dark --size 1280x800 --scale 2 --settle --snap settings.png
```
