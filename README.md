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

<p align="center">
  <a href="UNLICENSE"><img alt="License: Unlicense" src="https://img.shields.io/badge/license-Unlicense-orange.svg"></a>
  <a href="https://github.com/stagefright5/ansuz/releases/latest"><img alt="macOS 14+ Apple Silicon" src="https://img.shields.io/badge/macOS-14%2B%20Apple%20Silicon-black.svg"></a>
</p>

---

Named after **Ansuz (ᚨ)** — the Elder Futhark rune of voice, sound, breath, and inspiration — bringing keyboard-first control, minimalist macOS craft, hardware-accelerated HDR video, Spatial Audio, and per-video settings memory over a self-contained `libVLC 4.0` playback engine.

## Features

### 1. Deep Drill-Down Command Palette (`⌘⇧P`)
Opens everywhere across Home, Player, Compact PiP, and Settings modals with WAI-ARIA modal focus trapping, clickable breadcrumbs (`ᚨ Ansuz › Subtitle › Color › Silver`), numbered track/device/queue quick-jump (`audio > track > 2`), live color swatches, direct `>` / `/` path search, and **100% action coverage** across every setting, library item, playlist, stream, queue control, and window action.

![Deep Drill-Down Command Palette Demo](docs/demos/01-command-palette.webp)

---

### 2. Minimalist Player Chrome
Full-bleed auto-hiding top bar (macOS traffic-light safe, folder breadcrumb, Compact PiP mode, fullscreen) and bottom bar with left-aligned accent Play/Pause, **thick rectangular seek bar**, **graduated 0–200% volume meter** (green → yellow → red boost), scroll-wheel volume, quick track popovers, Hide-UI mode (`⌘⇧H`), bottom-center resume banner, and shortcut-aware OSD pills.

![Minimalist Player Chrome Demo](docs/demos/02-minimalist-chrome.webp)

---

### 3. Native macOS HDR Video, Spatial Audio & Per-Video Memory (`libVLC 4.0`)
Packages `libvlc.dylib`, `libvlccore.dylib`, 396 plugins, and Lua helpers directly inside `Ansuz.app/Contents/Resources/vlc/`, hosting an embedded AppKit `NSView` beneath Rune's transparent Metal canvas for zero-copy **VideoToolbox** 10-bit hardware decode, **`AVSampleBufferDisplayLayer`** (native HDR10 / HLG / Dolby Vision / EDR), and **`AVSampleBufferAudioRenderer`** (multichannel 5.1 & macOS Spatial Audio). Every per-video setting — Video/Audio/Subtitle tracks (including explicit Off & external `.srt`/`.ass`), live subtitle appearance, audio device, volume/mute, 10-band EQ, sync delays, speed, A–B loop, and video framing/filters — is saved automatically and restored on reopen, replay, or restart.

![Native macOS Engine & Audio Output Demo](docs/demos/03-native-macos-engine.webp)

---

### 4. 4-Tab Right Inspector (`⌘I`)
- **Subtitles:** Scrollable tracks, external `.srt`/`.ass`/`.vtt` loader, sync delay, size scale, live color/outline/background/bold styling, default language.
- **Audio:** Scrollable tracks & live macOS output device switcher, sync delay, 10-band interactive equalizer + presets.
- **Video:** Flip/rotate, fit/fill/1:1, aspect ratio, crop, brightness/contrast/saturation/gamma/hue filters.
- **Playback:** Speed (`0.25×`–`4.0×`), A–B loop, frame stepping, sleep timer, and live codec metadata.

![4-Tab Right Inspector Demo](docs/demos/04-inspector.webp)

---

### 5. Library & Queue Separation (`⌘1` · `⌘L` · `⌘U`)
Home dashboard (*Continue Watching*, *Listen Again*, *Frequently Visited Folders*), compact in-player library sidebar, Videos/Music/Network/Playlists/Recent views with natural episode sorting, M3U/M3U8 import, and a separate reorderable Queue drawer with persisted Repeat & Shuffle modes.

![Library and Queue Separation Demo](docs/demos/05-library-queue.webp)

---

### 6. Rebuilt Settings, Themes & Dynamic Dark/Light Icons (`⌘,`)
Keyword-searchable 12-category Settings modal with inline `(i)` tooltips, plain-English subtitle auto-detection rules, live Dark/Light/System theme & customizable hex accent color, flat 2D Dark & Light **Ansuz (ᚨ)** icons with live macOS Dock switching, dedicated Keyboard Shortcuts dialog (`⌘/`), viewport-clamped scrollable context menu, and native macOS menu bar.

![Rebuilt Settings, Themes and Dynamic Icons Demo](docs/demos/06-settings-themes.webp)

---

## Build & Bundle

```sh
# 1. Stage libVLC 4.0 runtime from /Applications/VLC.app (or pass --vlc-app <path>)
./scripts/stage-vlc.sh

# 2. Run unit, headless UI, Command Palette, persistence, and real libVLC decode tests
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

## License
Ansuz's own source code is dedicated to the public domain under **[The Unlicense](UNLICENSE)**.

## Attribution & Credits
- **Interface Design Inspiration:** Inspired by **[Juxtopposed](https://github.com/juxtopposed)**'s VLC Redesign concept (*"I Redesigned VLC After 25 Years"*, [Figma Community](https://www.figma.com/community/file/1691465999134370980), shared under CC BY 4.0).
- **Media Engine:** Powered by **[VideoLAN `libVLC 4.0`](https://www.videolan.org/vlc/)** (LGPL-2.1-or-later / GPL-2.0-or-later plugins — see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)). Ansuz is an independent, unofficial project and is not affiliated with or endorsed by VideoLAN.
- **Demo Video Footage:** Feature demos use **[Big Buck Bunny](https://www.bigbuckbunny.org/)** (© copyright 2008, Blender Foundation, licensed under CC BY 3.0).
- **UI Framework:** Built with **[Rune](https://github.com/anomalyco/rune)** (`anomalyco/rune`).
