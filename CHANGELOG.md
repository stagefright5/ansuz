# Changelog

All notable changes to **Ansuz (ᚨ)** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.2] - 2026-12-27

### Added
- **True Detached Floating macOS Picture-in-Picture Window** ([`40d1637a0bf1`](https://github.com/stagefright5/ansuz/commit/40d1637a0bf1)):
  - Clicking the top-bar PiP button, triggering **Enter/Exit Picture-in-Picture** in the Command Palette (`⌘⇧P`), right-clicking the video stage, or choosing **View → Picture-in-Picture** now detaches playback into a dedicated always-on-top floating macOS window (`NSFloatingWindowLevel`, joins all Spaces & floats over fullscreen apps, aspect-ratio locked to the video, rounded corners, edge-resizable, drag-anywhere, with hover-only transport/seek/mute/restore HUD and `Esc` return).
  - Transfers the live native `NSView` (`AVSampleBufferDisplayLayer` HDR + Spatial Audio + live subtitles) directly into the floating PiP window without interrupting playback, while displaying a clean **"Playing in Picture-in-Picture / Return Video to Window"** stage in the full-sized main window.
- **Shared Figma-Style GPU Cone Volume Slider in Bottom Bar & Audio Inspector Tab** ([`40d1637a0bf1`](https://github.com/stagefright5/ansuz/commit/40d1637a0bf1)):
  - Built a single reusable GPU vector cone volume component (`src/ui/volume.rs`) featuring a continuous smooth rounded horizontal cone track, Sutherland-Hodgman-clipped green → chartreuse → yellow → orange → red 0–200% gradient fill, subtle 100% midpoint tick, and unified drag/scroll-wheel/mute controls.
  - Mounted the same cone slider in both the bottom player control bar and a new **Volume** card at the top of the right Inspector's **Audio** tab (`0%` / `100%` / `200%` scale captions).
- **The Unlicense & README Feature Demo Videos** ([`18d95bad8669`](https://github.com/stagefright5/ansuz/commit/18d95bad8669)):
  - Dedicated Ansuz's source code to the public domain under **[The Unlicense](UNLICENSE)** (`license = "Unlicense"` in `Cargo.toml`).
  - Reordered `README.md` features (Command Palette first, Minimalist Chrome second, Native macOS Engine third, followed by 4-Tab Inspector, Library & Queue, and Settings/Themes/Dynamic Icons) and embedded 6 looping truecolor animated WebP feature demos (`docs/demos/01-*.webp` .. `06-*.webp`) recorded with open-licensed *Big Buck Bunny* (Blender Foundation, CC BY 3.0) footage.

### Fixed
- **Automatic OSD Dismissal & Background Engine Wakes Without Cursor Movement** ([`40d1637a0bf1`](https://github.com/stagefright5/ansuz/commit/40d1637a0bf1)):
  - Wired a thread-safe late-bound `SharedWaker` into `libVLC`'s callback context and worker thread so playback events wake the UI loop immediately.
  - Added centralized Rune keyed timer scheduling (`WakeKey`) for OSD dismissal (`1.6s`), chrome/cursor auto-hide, resume prompt timeout, and sleep timer so top-left OSD hints disappear reliably on time even while paused or with a stationary cursor.
- **Fullscreen Mouse Cursor Auto-Hide (Independent of Controls Visibility / `⌘⇧H`)** ([`40d1637a0bf1`](https://github.com/stagefright5/ansuz/commit/40d1637a0bf1)):
  - Replaced one-way bar hover tracking with symmetric `on_hover_change` tracking and wired `App::on_placement` + `App::on_focus` to clear stale top-bar hover on fullscreen entry and restore the cursor when unfocused.
  - Automatically hides the mouse cursor in fullscreen playback after pointer inactivity (`Cursor::Hidden` + AppKit `+[NSCursor setHiddenUntilMouseMoves:]`) while keeping keyboard OSD actions (`↑`/`↓`/`←`/`→`/`M`) from unhiding the cursor and keeping mouse visibility strictly decoupled from controls visibility (`⌘⇧H` / `auto_hide_controls`).
  - Added 5 new headless runtime & unit tests covering keyed OSD expiry, fullscreen cursor auto-hide + `⌘⇧H` decoupling, shared bottom/inspector cone volume sliders, detached PiP window lifecycle, and late-bound `SharedWaker` (`17 / 17` passing, 0 warnings).

## [0.2.1] - 2026-12-27

### Added
- **Complete Per-Video & Playback Settings Persistence** ([`33e580ba4c96`](https://github.com/stagefright5/ansuz/commit/33e580ba4c96)):
  - Expanded per-video `MediaPrefs` (saved in `library.json`) to preserve **every** player setting across reopens, replays, stops, and restarts:
    - **Tracks & Devices:** Video track (including explicit Off), Audio track (including explicit Off), Subtitle track (including explicit Off & manually loaded external `.srt`/`.ass`/`.vtt` files), and preferred macOS Audio Output Device (auto-restored when connected).
    - **Audio & EQ:** Per-video Volume & Mute (reverting safely to startup volume for brand-new videos) and full 10-band Audio Equalizer state (enabled, preset, preamp, all 10 bands).
    - **Playback & Loops:** Playback speed, A–B Loop (`Set A` / `Set B`), plus persisted global Repeat Mode (`Off` / `All` / `One`) and Shuffle in `config.json`.
    - **Video Framing & Filters:** Fit/Fill/1:1 Original, Horizontal/Vertical Flip, Rotation (`0°`–`270°`), Aspect Ratio, Crop Ratio, and Color Adjustments (Brightness, Contrast, Saturation, Gamma, Hue).
  - Always re-synchronizes engine volume, mute, rate, equalizer, A–B loop, and video parameters when switching videos so overrides from one video never bleed into another.
  - Expanded cross-restart automated test coverage verifying every persisted field across reopen, video switching, quit & relaunch, and replay.

## [0.2.0] - 2026-12-27

### Added
- **Per-Video Track, Subtitle Appearance & Playback Persistence** ([`5cb988ab0ef9`](https://github.com/stagefright5/ansuz/commit/5cb988ab0ef9)):
  - Persists per-video `MediaPrefs` in `library.json` (keyed by canonical media path) across reopens, replays, stops, and app restarts: selected **Audio Track** (ID + name + index fallback), **Subtitle Track** (including explicit **Off** state), manually loaded external `.srt`/`.ass`/`.vtt` files, **Subtitle Appearance** (text color, size scale, outline thickness, background opacity, bold), **Subtitle & Audio Sync Delays**, playback speed, and video framing/color adjustments.
  - Added global persisted `subtitle_scale` in `config.json` (exposed across Settings → Subtitles, Inspector → Subtitles, and `⌘⇧P`), automatic `default_subtitle_lang` fallback on first open, and `on_quit_cleanup` flush on `⌘Q` / window close.
  - Added **"Reset Saved Settings for Current Video"** to the Command Palette (`⌘⇧P`) and quick Outline / Background Opacity / Bold controls to the Inspector's Subtitles tab.
  - Added headless cross-restart persistence tests and a real multi-track `libVLC 4.0` integration test (`12 / 12` passing).

### Changed
- **Full Ansuz (ᚨ) Brand Identity & Pure `ᚨ` × Play Prism App Icons** ([`5cb988ab0ef9`](https://github.com/stagefright5/ansuz/commit/5cb988ab0ef9)):
  - Removed all traffic-cone imagery and user-facing VLC branding (`VLC Orange` → `Ansuz Amber`, `App Icon (Ansuz ᚨ)`, `Real-Time Decoder Priority`, `Bundled Media Engine`, `graduated 0–200% volume meter`) while keeping technical attribution to VideoLAN `libVLC 4.0` and [Juxtopposed](https://github.com/juxtopposed).
  - Redesigned flat 2D Dark & Light app icons (`.icns`, Retina PNGs, Settings previews, and vector SVG emblems) as a chiseled Elder Futhark **`ᚨ`** cradling a Forge-Amber **Play Prism (`▶`)** aligned at 31.5° inside a minimalist arcane halo ring with an amber acoustic resonance arc.

### Fixed
- **Live libVLC 4.0 Subtitle Styling Without Media Reload or Track Loss** ([`5cb988ab0ef9`](https://github.com/stagefright5/ansuz/commit/5cb988ab0ef9)):
  - Fixed VLC 4.0 ignoring `:freetype-*` media options by applying `freetype-color`, `freetype-outline-thickness`, `freetype-background-opacity`, and `freetype-bold` directly via `libvlccore`'s `config_PutInt`, with instant in-place SPU refresh on color/outline/opacity changes so Audio and Subtitle tracks are never reset.
  - Routed Inspector and bottom-bar Quick Popover track/device/subtitle clicks through centralized `AppState` persistence methods, cleared stale tracks on media switch, and prevented reopening a half-watched video from overwriting its saved resume timestamp with `0:00`.

## [0.1.0] - 2026-12-27

### Added
- **Deep Drill-Down Command Palette (`⌘⇧P`)** ([`1cf71f21cc86`](https://github.com/stagefright5/ansuz/commit/1cf71f21cc86)):
  - Opens globally from every view, screen, and modal (Home, Player, Compact PiP, Settings, Hotkeys, Open Stream, Hidden UI) with WAI-ARIA modal focus trapping and automatic focus restoration.
  - Multi-level drill-down with clickable breadcrumbs (`ᚨ Ansuz › Subtitle › Color › Silver`, `ᚨ Ansuz › Audio › Audio Track › 2`, `ᚨ Ansuz › Video › Color Adjustments › Brightness`), `Backspace` / `⌘←` back navigation, numbered track/device/queue quick-jump, live color swatches, active badges, and direct `>` / `/` path search.
  - Added to the native macOS menu bar and Keyboard Shortcuts dialog (`⌘/`).
- **100% Full-App Command Palette Action Coverage** ([`22d95f10166d`](https://github.com/stagefright5/ansuz/commit/22d95f10166d)):
  - Dedicated **Library & Playlists** domain (play/enqueue any library item, continue recent media, sort order, Grid/List view, watched folders pin/browse/remove, playlists open/add-current/create, import `.m3u`/`.m3u8`, delete saved streams, rescan/browse/clear filters).
  - Complete **Queue Controls** (jump, remove by item, move active up/down, cycle repeat, toggle shuffle, clear queue), **Compact PiP Mode** toggle, relative speed/volume/audio-delay/subtitle-delay steps, EQ preamp & Flat reset, video hue & full transform reset, quick popovers, resume/error banner actions, and control pinning.
- **Live libVLC 4 Subtitle Styling** ([`1cf71f21cc86`](https://github.com/stagefright5/ansuz/commit/1cf71f21cc86)):
  - Persisted Subtitle Text Color (White, Silver, Yellow, Gold, Cyan, Lime, Amber, Gray, Black), Outline Thickness (`None` / `Thin` / `Normal` / `Thick`), Background Box Opacity (`0%`–`100%`), and Bold weight — wired via `libvlc_media_add_option` (`:freetype-color`, `:freetype-outline-thickness`, `:freetype-background-opacity`, `:freetype-bold`) with seamless live re-apply and exposed across Settings, Inspector, and the Command Palette.
- **Repository Documentation & Release Process** ([`028510a4f1c1`](https://github.com/stagefright5/ansuz/commit/028510a4f1c1)):
  - Added `AGENTS.md` codifying the macOS native pipeline, Command Palette contract, GitHub author hygiene, `CHANGELOG.md` 12-char hash references, and `gh release` workflow.
  - Updated `README.md` with adaptive Dark/Light app icons and direct attribution to [Juxtopposed](https://github.com/juxtopposed).

### Changed
- **Runic VLC Cone × "A" (Ansuz) Hybrid App Icons** ([`22d95f10166d`](https://github.com/stagefright5/ansuz/commit/22d95f10166d), [`028510a4f1c1`](https://github.com/stagefright5/ansuz/commit/028510a4f1c1)):
  - Redesigned both Dark and Light flat 2D icons (`.icns`, Retina PNGs, Settings previews, and vector SVG emblems) as a dynamic tilted VLC traffic cone with a crisp white reflective stripe, angled cone base, carved central "A" prism counter, and three razor-tapered piercing calligraphic rune blades framed inside a subtle arcane ring — readable down to 32 px in Dark and Light macOS Docks.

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
  - Supersampled flat 2D Dark & Light icons with bundled `.icns` assets and live macOS Dock icon switching (`Auto` / `Dark` / `Light`).
- **Self-Contained macOS App Packaging** ([`769ad24f11d3`](https://github.com/stagefright5/ansuz/commit/769ad24f11d3)):
  - `./scripts/stage-vlc.sh` and `./scripts/bundle-mac.sh` build and ad-hoc sign a standalone `Ansuz.app` with bundled `libvlc.dylib`, `libvlccore.dylib`, 396 plugins, and Lua helpers.

[Unreleased]: https://github.com/stagefright5/ansuz/compare/v0.2.2...HEAD
[0.2.2]: https://github.com/stagefright5/ansuz/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/stagefright5/ansuz/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/stagefright5/ansuz/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/stagefright5/ansuz/compare/v0.0.1...v0.1.0
[0.0.1]: https://github.com/stagefright5/ansuz/releases/tag/v0.0.1
