# Changelog

All notable changes to **Ansuz (ᚨ)** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- **Full-App Command Palette Action Coverage** ([`22d95f10166d`](https://github.com/stagefright5/ansuz/commit/22d95f10166d)):
  - Every action in Ansuz is now triggerable via `⌘⇧P`, adding a dedicated **Library & Playlists** domain (play or enqueue any library item, continue recent media, sort order, Grid/List view, watched folders pin/browse/remove, playlists open/add-current/create, import `.m3u`/`.m3u8`, delete saved streams, rescan/browse/clear filters), complete **Queue Controls** (jump, remove by item, move active up/down, cycle repeat, toggle shuffle, clear queue), **Compact PiP Mode** toggle, relative speed/volume/audio-delay/subtitle-delay steps, EQ preamp & reset, video hue & full transform reset, quick popovers, resume/error banner actions, and control-pinning.
- **Deep Drill-Down Command Palette (`⌘⇧P`)** ([`1cf71f21cc86`](https://github.com/stagefright5/ansuz/commit/1cf71f21cc86)):
  - Opens globally from every view, screen, and modal (Home, Player, Compact PiP, Settings, Hotkeys, Open Stream, Hidden UI) with WAI-ARIA modal focus trapping and automatic focus return.
  - Deep multi-level drill-down with clickable breadcrumbs (`ᚨ Ansuz › Subtitle › Color › Silver`, `ᚨ Ansuz › Audio › Audio Track › 2`, `ᚨ Ansuz › Video › Color Adjustments › Brightness`), `Backspace` / `⌘←` back navigation, numbered track/device/queue quick-jump, live color swatches, active badges, and direct `>` / `/` path search across all settings, tracks, output devices, and playback commands.
  - Added to native macOS menu bar and Keyboard Shortcuts dialog (`⌘/`).
- **Live libVLC 4 Subtitle Styling** ([`1cf71f21cc86`](https://github.com/stagefright5/ansuz/commit/1cf71f21cc86)):
  - Added persisted Subtitle Text Color (White, Silver, Yellow, Gold, Cyan, Lime, Amber, Gray, Black), Outline Thickness (`None` / `Thin` / `Normal` / `Thick`), Background Box Opacity (`0%`–`100%`), and Bold weight — wired via `libvlc_media_add_option` (`:freetype-color`, `:freetype-outline-thickness`, `:freetype-background-opacity`, `:freetype-bold`) with seamless live re-apply and exposed across Settings, Inspector, and the Command Palette.

### Changed
- **VLC Cone × "A" (Ansuz) Hybrid App Icons** ([`22d95f10166d`](https://github.com/stagefright5/ansuz/commit/22d95f10166d)):
  - Redesigned both Dark and Light flat 2D icons (`.icns`, Retina PNGs, Settings previews, and vector SVG emblems) as a clean architectural hybrid of a striped VLC traffic cone and capital **"A"** for Ansuz, with the bold white reflective stripe forming the "A" crossbar and tuned for instant contrast down to 32 px in Dark and Light macOS Docks.

## [0.0.1] - 2026-12-27

### Added
- **Initial release of Ansuz (ᚨ)** ([`769ad24f11d3`](https://github.com/stagefright5/ansuz/commit/769ad24f11d3)) — macOS-native GPU-rendered media player built with `anomalyco/rune` over a self-contained bundled `libVLC 4.0` runtime.
- **Native macOS Hardware Video, HDR & Spatial Audio Pipeline** ([`769ad24f11d3`](https://github.com/stagefright5/ansuz/commit/769ad24f11d3)):
  - Hosts a dedicated AppKit `NSView` beneath Rune's transparent Metal canvas via `libvlc_media_player_set_nsobject` for zero-copy **VideoToolbox** 10-bit hardware decoding and **`AVSampleBufferDisplayLayer`** native HDR10 / HLG / Dolby Vision / EDR rendering.
  - Defaults audio output to **`avsamplebuffer`** (`AVSampleBufferAudioRenderer`) for native multichannel 5.1 & macOS Spatial Audio, with live switching to `auhal` or `any`.
  - Automatic `NativeSurface` / `vmem` fallback for headless tests and Retina snapshot verification.
- **Modern Player Chrome & Controls** ([`769ad24f11d3`](https://github.com/stagefright5/ansuz/commit/769ad24f11d3)):
  - Full-bleed auto-hiding top bar (macOS traffic-light safe, folder breadcrumb, Compact PiP toggle, fullscreen) and bottom playback bar with thick rectangular seek bar, cone-shaped 0–200% volume slider, scroll-wheel volume, bottom-center resume banner, and shortcut-aware OSD pill.
- **4-Tab Right Inspector** ([`769ad24f11d3`](https://github.com/stagefright5/ansuz/commit/769ad24f11d3)):
  - **Subtitles:** Scrollable tracks, external `.srt`/`.ass`/`.vtt` loader, delay slider, size scale, preferred language.
  - **Audio:** Scrollable tracks & live macOS output device switcher, sync delay, 10-band interactive equalizer with presets.
  - **Video:** Flip/rotate, fit/fill/1:1, aspect ratio, crop, brightness/contrast/saturation/gamma adjustments.
  - **Playback:** Speed controls (`0.25×`–`4.0×`), A–B loop, frame step, sleep timer, codec/stream metadata.
- **Library & Queue Separation** ([`769ad24f11d3`](https://github.com/stagefright5/ansuz/commit/769ad24f11d3)):
  - Home dashboard (*Continue Watching*, *Listen Again*, *Frequently Visited Folders*), compact in-player library sidebar, Videos/Music/Network/Playlists/Recent views with natural episode sorting, M3U import, and separate reorderable Queue drawer.
- **Rebuilt 12-Category Settings & UX Polish** ([`769ad24f11d3`](https://github.com/stagefright5/ansuz/commit/769ad24f11d3)):
  - Keyword-searchable 12-category Settings modal with inline `(i)` tooltips, plain-English subtitle auto-detection rules, Light/Dark/System theme & custom hex accent color, dedicated Keyboard Shortcuts dialog (`⌘/`), viewport-clamped scrollable context menu & popovers, and native macOS menu bar.
- **Dock-Optimized Flat 2D Dark & Light Magic Rune Icons** ([`769ad24f11d3`](https://github.com/stagefright5/ansuz/commit/769ad24f11d3)):
  - Supersampled flat 2D Dark & Light icons with bold mitered bind-rune geometry, bundled `.icns` assets, and live macOS Dock icon switching (`Auto` / `Dark` / `Light`).
- **Self-Contained macOS App Packaging** ([`769ad24f11d3`](https://github.com/stagefright5/ansuz/commit/769ad24f11d3)):
  - `./scripts/stage-vlc.sh` and `./scripts/bundle-mac.sh` build and ad-hoc sign a standalone `Ansuz.app` with bundled `libvlc.dylib`, `libvlccore.dylib`, 396 plugins, and Lua helpers.

[Unreleased]: https://github.com/stagefright5/ansuz/compare/v0.0.1...HEAD
[0.0.1]: https://github.com/stagefright5/ansuz/releases/tag/v0.0.1
