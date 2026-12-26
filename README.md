<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/icon-dark-256.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/icon-light-256.png">
    <img alt="Ansuz (ᚨ) App Icon" src="assets/icon-dark-256.png" width="144" height="144">
  </picture>
</p>

<h1 align="center">Ansuz (ᚨ)</h1>

<p align="center">
  <strong>A macOS-native, GPU-rendered Rust media player built with <a href="https://github.com/anomalyco/rune">Rune</a> on a self-contained bundled <code>libVLC 4.0</code> engine.</strong>
</p>

---

Named after **Ansuz (ᚨ)** — the Elder Futhark rune of voice, sound, breath, and inspiration — bringing native macOS craft, hardware-accelerated HDR video, Spatial Audio, and keyboard-first control over a self-contained `libVLC 4.0` playback engine.

## Features
- **Native macOS HDR Video & Spatial Audio (`libVLC 4.0`):** Packages `libvlc.dylib`, `libvlccore.dylib`, 396 VLC plugins, and Lua helpers directly inside `Ansuz.app/Contents/Resources/vlc/`, hosting an embedded AppKit `NSView` beneath Rune's transparent Metal canvas for zero-copy **VideoToolbox** 10-bit hardware decode, **`AVSampleBufferDisplayLayer`** (native HDR10 / HLG / Dolby Vision / EDR), and **`AVSampleBufferAudioRenderer`** (multichannel 5.1 & macOS Spatial Audio).
- **Deep Drill-Down Command Palette (`⌘⇧P`):** Opens everywhere across Home, Player, Compact PiP, and Settings modals with WAI-ARIA modal focus trapping, clickable breadcrumb navigation (`ᚨ Ansuz › Subtitle › Color › Silver`), numbered track/device/queue quick-jump (`Audio Track › 2`), live color swatches, direct `>` path search, and **100% action coverage** across every setting, library item, playlist, stream, queue control, and window action.
- **Minimalist Player Chrome:** Full-bleed auto-hiding top bar (macOS traffic-light safe, folder breadcrumb, Compact PiP mode, fullscreen) and bottom bar with left-aligned accent Play/Pause, **thick rectangular seek bar**, **graduated 0–200% volume meter** (green → yellow → red boost), scroll-wheel volume, bottom-center resume banner, and shortcut-aware OSD pill.
- **4-Tab Right Inspector:** `Subtitles` (scrollable tracks, external `.srt`/`.ass`/`.vtt` load, sync delay, size scale, live freetype color/outline/background/bold styling, default language), `Audio` (scrollable tracks & live macOS output device switcher, sync delay, 10-band interactive equalizer + presets), `Video` (flip/rotate, fit/fill/1:1, aspect ratio, crop, brightness/contrast/saturation/gamma/hue), and `Playback` (speed, A–B loop, frame step, sleep timer, codec metadata).
- **Library & Queue Separation:** Home dashboard (*Continue Watching*, *Listen Again*, *Frequently Visited Folders*), compact in-player library sidebar, Videos/Music/Network/Playlists/Recent views with natural episode sorting, M3U/M3U8 import, and a separate reorderable Queue drawer.
- **Rebuilt Settings & Dynamic Dark/Light Icons:** Keyword-searchable 12-category Settings modal with inline `(i)` tooltips, plain-English subtitle auto-detection rules, Light/Dark/System theme & customizable hex accent color, flat 2D Dark & Light **Ansuz (ᚨ)** icons with live Dock switching, dedicated Keyboard Shortcuts dialog (`⌘/`), viewport-clamped scrollable context menu, and native macOS menu bar.

## Build & Bundle

```sh
# 1. Stage VLC 4 runtime from /Applications/VLC.app (or pass --vlc-app <path>)
./scripts/stage-vlc.sh

# 2. Run unit, headless UI, Command Palette, and real libVLC decode tests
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
./target/debug/ansuz --scene palette-root-dark --size 1280x800 --scale 2 --settle --snap palette.png
./target/debug/ansuz --scene settings-dark --size 1280x800 --scale 2 --settle --snap settings.png
```

## Attribution & Credits
- **Interface Design Inspiration:** Inspired by **[Juxtopposed](https://github.com/juxtopposed)**'s VLC Redesign concept (*"I Redesigned VLC After 25 Years"*, [Figma Community](https://www.figma.com/community/file/1691465999134370980), shared under CC BY 4.0).
- **Media Engine:** Powered by **[VideoLAN `libVLC 4.0`](https://www.videolan.org/vlc/)** (LGPL-2.1-or-later / GPL-2.0-or-later plugins — see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)). Ansuz is an independent, unofficial project and is not affiliated with or endorsed by VideoLAN.
- **UI Framework:** Built with **[Rune](https://github.com/anomalyco/rune)** (`anomalyco/rune`).
