mod icons;
mod library;
mod macos_icon;
mod palette;
mod persistence;
mod shortcuts;
mod state;
mod theme;
mod ui;
mod vlc;

use std::path::PathBuf;

use rune::{App, AppSpec, ColorScheme, MacWindowOptions, Waker};

use crate::state::{AppState, InspectorTab, SettingsCategory, ViewMode};
use crate::theme::ThemeMode;
use crate::ui::root_view;

fn is_headless_invocation() -> bool {
    rune::is_headless()
        || std::env::args().any(|a| {
            matches!(
                a.as_str(),
                "--snap"
                    | "--tree"
                    | "--list-scenes"
                    | "--script"
                    | "--strip"
                    | "--video"
                    | "--trace"
                    | "--frames"
                    | "--first-pixels"
            )
        })
}

fn setup(s: &mut AppState, wake: Waker) {
    s.engine.set_waker(wake);
}

fn poll(s: &mut AppState, dt: f64, tx: &mut rune::Tx) -> bool {
    let is_pip = tx.window_key() == Some(crate::ui::pip::PIP_WINDOW_KEY);
    if !is_pip {
        s.sync_window_metadata(tx);
    }
    let demo_moved = s.advance_demo_reel(dt);
    let engine_changed = s.poll_engine();
    s.sync_timers_and_cursor(tx);
    demo_moved || engine_changed
}

fn default_state() -> AppState {
    AppState::new(is_headless_invocation(), None, None)
}

fn main() {
    let headless = is_headless_invocation();
    if !headless {
        rune::prewarm_gpu();
    }
    rune::set_app_id("com.stagefright5.ansuz");

    let spec = AppSpec::<AppState> {
        setup: Some(setup),
        poll: Some(poll),
        scenes: &[
            ("home-dark", |s| {
                s.settings.theme_mode = ThemeMode::Dark;
                s.view_mode = ViewMode::Home;
                s.settings_open = false;
            }),
            ("player-dark", |s| {
                s.settings.theme_mode = ThemeMode::Dark;
                s.view_mode = ViewMode::Player;
                s.compact_library_open = false;
                s.queue_open = false;
                s.inspector_tab = None;
                s.settings_open = false;
            }),
            ("player-light", |s| {
                s.settings.theme_mode = ThemeMode::Light;
                s.view_mode = ViewMode::Player;
                s.compact_library_open = false;
                s.queue_open = false;
                s.inspector_tab = None;
                s.settings_open = false;
            }),
            ("player-inspector", |s| {
                s.settings.theme_mode = ThemeMode::Dark;
                s.view_mode = ViewMode::Player;
                s.compact_library_open = false;
                s.queue_open = false;
                s.inspector_tab = Some(InspectorTab::Subtitles);
                s.settings_open = false;
            }),
            ("player-inspector-audio", |s| {
                s.settings.theme_mode = ThemeMode::Dark;
                s.view_mode = ViewMode::Player;
                s.inspector_tab = Some(InspectorTab::Audio);
                s.eq_enabled = true;
                s.apply_eq_preset("Cinema");
            }),
            ("player-pip", |s| {
                s.settings.theme_mode = ThemeMode::Dark;
                s.view_mode = ViewMode::Player;
                s.pip_open = true;
            }),
            ("player-library-queue", |s| {
                s.settings.theme_mode = ThemeMode::Dark;
                s.view_mode = ViewMode::Player;
                s.compact_library_open = true;
                s.queue_open = true;
                s.inspector_tab = None;
                s.settings_open = false;
            }),
            ("settings-dark", |s| {
                s.settings.theme_mode = ThemeMode::Dark;
                s.view_mode = ViewMode::Player;
                s.settings_open = true;
                s.settings_category = SettingsCategory::General;
                s.settings_advanced_open = true;
            }),
            ("settings-subtitles", |s| {
                s.settings.theme_mode = ThemeMode::Dark;
                s.view_mode = ViewMode::Player;
                s.settings_open = true;
                s.settings_category = SettingsCategory::Subtitles;
                s.settings_advanced_open = true;
            }),
            ("settings-light", |s| {
                s.settings.theme_mode = ThemeMode::Light;
                s.view_mode = ViewMode::Home;
                s.settings_open = true;
                s.settings_category = SettingsCategory::General;
                s.settings_advanced_open = false;
            }),
            ("player-subs-many", |s| {
                s.settings.theme_mode = ThemeMode::Dark;
                s.view_mode = ViewMode::Player;
                s.active_popover = Some(crate::state::QuickPopover::Subtitles);
                s.subtitle_tracks = (1..=38)
                    .map(|i| vlc::TrackInfo {
                        id: format!("s{i}"),
                        name: format!("Track {i} - [Language {i}]"),
                        language: None,
                        codec: "SRT".into(),
                        selected: i == 1,
                        kind: vlc::TrackKind::Subtitle,
                        width: 0,
                        height: 0,
                        channels: 0,
                        sample_rate: 0,
                    })
                    .collect();
            }),
            ("player-context-menu", |s| {
                s.settings.theme_mode = ThemeMode::Dark;
                s.view_mode = ViewMode::Player;
                s.context_menu = Some(crate::state::ContextMenuPos { x: 1120.0, y: 740.0 });
            }),
            ("player-resume-osd", |s| {
                s.settings.theme_mode = ThemeMode::Dark;
                s.view_mode = ViewMode::Player;
                s.resume_prompt = Some(crate::state::ResumePrompt {
                    path: "/demo/S01/The_Wand_S01E05.mp4".into(),
                    position_ms: 412_000,
                    shown_at: std::time::Instant::now(),
                });
                s.show_osd("Volume 115%", Some("↑"));
            }),
            ("palette-root-dark", |s| {
                s.settings.theme_mode = ThemeMode::Dark;
                s.view_mode = ViewMode::Player;
                s.command_palette.open = true;
                s.command_palette.path.clear();
                s.command_palette.query = rune::TextEdit::new("");
                s.command_palette.selected = 0;
            }),
            ("palette-subtitle-color", |s| {
                s.settings.theme_mode = ThemeMode::Dark;
                s.view_mode = ViewMode::Player;
                s.command_palette.open = true;
                s.command_palette.path = vec![
                    palette::PaletteNodeId::Subtitle,
                    palette::PaletteNodeId::SubtitleColor,
                ];
                s.command_palette.query = rune::TextEdit::new("sil");
                s.command_palette.selected = 0;
            }),
            ("palette-audio-track", |s| {
                s.settings.theme_mode = ThemeMode::Dark;
                s.view_mode = ViewMode::Home;
                s.command_palette.open = true;
                s.command_palette.path = vec![
                    palette::PaletteNodeId::Audio,
                    palette::PaletteNodeId::AudioTrack,
                ];
                s.command_palette.query = rune::TextEdit::new("");
                s.command_palette.selected = 1;
            }),
            ("palette-light", |s| {
                s.settings.theme_mode = ThemeMode::Light;
                s.view_mode = ViewMode::Home;
                s.settings_open = true;
                s.command_palette.open = true;
                s.command_palette.path.clear();
                s.command_palette.query = rune::TextEdit::new("subtitle color");
                s.command_palette.selected = 0;
            }),
        ],
        ..AppSpec::new(
            "Ansuz",
            (1280.0, 800.0),
            default_state,
            root_view,
        )
    };

    let base = App::new(spec)
        .color_scheme(ColorScheme::Dark)
        .transparent(true)
        .macos_window(MacWindowOptions::default())
        .on_key_capture(shortcuts::handle_key_capture)
        .on_focus(|s, focused, tx| {
            s.on_window_focus_changed(focused, tx);
        })
        .on_placement(|s, placement, _| s.on_window_placement_changed(placement))
        .on_open_files(|s, files, _| {
            s.open_paths(files);
        })
        .on_close(|s, _| {
            s.close_pip_window_only();
        })
        .on_quit_cleanup(std::time::Duration::from_secs(2), |s, cleanup, _| {
            s.flush_on_quit();
            cleanup.finish();
        });

    let app = shortcuts::native_menu_items()
        .into_iter()
        .fold(base, App::menu_item);

    let handle = app.handle();
    let ready_handle = handle.clone();

    // Support opening a file passed via CLI argument when launching interactively
    let cli_media: Vec<PathBuf> = if headless {
        Vec::new()
    } else {
        rune::extra_args()
            .iter()
            .map(PathBuf::from)
            .filter(|p| p.exists())
            .collect()
    };

    app.init(move || AppState::new(headless, Some(handle), None))
        .on_ready(move |_| {
            let h = ready_handle.clone();
            let cli = cli_media.clone();
            h.update(move |s, tx| {
                let scheme = s.color_scheme();
                tx.set_color_scheme(scheme);
                s.sync_dock_icon(true);
                s.sync_window_metadata(tx);
                if !cli.is_empty() {
                    s.open_paths(&cli);
                } else if s.settings.auto_scan_folders && !s.store.folders.is_empty() {
                    s.trigger_library_scan();
                }
            });
        })
        .run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::{natural_cmp, parse_m3u_playlist, SortOrder};
    use crate::persistence::{AppSettings, SubtitleAutoDetect};
    use crate::vlc::PlaybackStatus;
    use rune::{Env, Runtime};

    fn headless_rt() -> Runtime<AppState> {
        let mut rt = Runtime::new(
            AppState::new(true, None, None),
            root_view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 2.0,
            },
        );
        rt.state.view_mode = ViewMode::Player;
        rt.frame(0.0);
        rt
    }

    #[test]
    fn natural_episode_sorting_orders_correctly() {
        let mut eps = vec!["S01E10.mp4", "S01E02.mp4", "S01E01.mp4", "S01E11.mp4"];
        eps.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(eps, vec!["S01E01.mp4", "S01E02.mp4", "S01E10.mp4", "S01E11.mp4"]);
    }

    #[test]
    fn m3u_parser_extracts_titles_and_urls() {
        let sample = "#EXTM3U\n#EXTINF:-1,Lofi Radio\nhttps://example.com/lofi.m3u8\nhttps://example.com/raw.mp3\n";
        let streams = parse_m3u_playlist(sample, "Test");
        assert_eq!(streams.len(), 2);
        assert_eq!(streams[0].name, "Lofi Radio");
        assert_eq!(streams[0].url, "https://example.com/lofi.m3u8");
        assert_eq!(streams[1].name, "raw.mp3");
    }

    #[test]
    fn settings_json_round_trip() {
        let mut s = AppSettings::default();
        s.accent_hex = "#10B981".into();
        s.subtitle_auto_detect = SubtitleAutoDetect::ExactMatch;
        s.allow_volume_boost_200 = false;
        let json = serde_json::to_string(&s).unwrap();
        let parsed: AppSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.accent_hex, "#10B981");
        assert_eq!(parsed.subtitle_auto_detect, SubtitleAutoDetect::ExactMatch);
        assert!(!parsed.allow_volume_boost_200);
    }

    #[test]
    fn queue_reorder_and_remove_preserves_playing_index() {
        let mut s = AppState::new(true, None, None);
        assert_eq!(s.queue.len(), 3);
        assert_eq!(s.queue_index, Some(0));
        s.move_queue_item(0, 2);
        assert_eq!(s.queue_index, Some(2));
        s.remove_queue_item(0);
        assert_eq!(s.queue.len(), 2);
        assert_eq!(s.queue_index, Some(1));
    }

    #[test]
    fn headless_play_pause_and_inspector_interactions() {
        let mut rt = headless_rt();
        assert_eq!(rt.state.status, PlaybackStatus::Playing);

        let (px, py) = rt.find("ctrl-play-pause").expect("play button mounted");
        rt.pointer_down(px, py);
        rt.pointer_up(px, py);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.status, PlaybackStatus::Paused);

        let (ix, iy) = rt.find("ctrl-inspector-toggle").expect("inspector toggle");
        rt.pointer_down(ix, iy);
        rt.pointer_up(ix, iy);
        rt.frame(2.0 / 60.0);
        assert_eq!(rt.state.inspector_tab, Some(InspectorTab::Subtitles));
        assert!(rt.find("player-inspector-sidebar").is_some());
    }

    #[test]
    fn headless_seek_and_cone_volume_drag() {
        let mut rt = headless_rt();
        let (sx, sy) = rt.find("ctrl-seek-bar").expect("seek bar");
        rt.pointer_down(sx + 40.0, sy);
        rt.pointer_move(sx + 90.0, sy);
        rt.pointer_up(sx + 90.0, sy);
        rt.frame(1.0 / 60.0);
        assert!(rt.state.position > 0.0 && rt.state.position <= 1.0);

        let (vx, vy) = rt.find("ctrl-volume-cone").expect("cone volume");
        rt.pointer_down(vx + 30.0, vy);
        rt.pointer_move(vx + 36.0, vy);
        rt.pointer_up(vx + 36.0, vy);
        rt.frame(2.0 / 60.0);
        assert!(rt.state.volume >= 100 && rt.state.volume <= 200);
    }

    #[test]
    fn headless_library_sort_and_settings_theme_switch() {
        let mut rt = headless_rt();
        // Navigate to Home via the top bar VLC cone button (real user flow)
        let (hx, hy) = rt.find("top-cone-home").expect("home cone button");
        rt.pointer_down(hx, hy);
        rt.pointer_up(hx, hy);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.view_mode, ViewMode::Home);

        let (sort_x, sort_y) = rt.find("lib-sort-btn").expect("sort button");
        rt.pointer_down(sort_x, sort_y);
        rt.pointer_up(sort_x, sort_y);
        rt.frame(2.0 / 60.0);
        assert_eq!(rt.state.library_sort, SortOrder::DateDesc);

        let (set_x, set_y) = rt.find("home-settings-btn").expect("settings btn");
        rt.pointer_down(set_x, set_y);
        rt.pointer_up(set_x, set_y);
        rt.frame(3.0 / 60.0);
        assert!(rt.state.settings_open);

        // Switching accent color updates theme hex
        let (acc_x, acc_y) = rt.find("accent-emerald").expect("emerald accent swatch");
        rt.pointer_down(acc_x, acc_y);
        rt.pointer_up(acc_x, acc_y);
        rt.frame(4.0 / 60.0);
        assert_eq!(rt.state.settings.accent_hex, "#10B981");

        // Clicking Close closes settings modal
        let (cx, cy) = rt.find("settings-close-btn").expect("settings close btn");
        rt.pointer_down(cx, cy);
        rt.pointer_up(cx, cy);
        rt.frame(5.0 / 60.0);
        assert!(!rt.state.settings_open);
    }

    #[test]
    fn audit_fixes_scrollability_pip_clamping_search_and_non_colliding_rows() {
        use rune::WheelEvent;

        // 1. Settings search matches inner keywords (not just category labels)
        assert!(SettingsCategory::Audio.matches_query("avsamplebuffer"));
        assert!(SettingsCategory::Audio.matches_query("boost"));
        assert!(SettingsCategory::General.matches_query("icon"));
        assert!(SettingsCategory::Controls.matches_query("wheel"));
        assert!(!SettingsCategory::Network.matches_query("avsamplebuffer"));

        // 2. Auto-hide transition triggers redraw in poll_engine()
        let mut s = AppState::new(true, None, None);
        s.controls_pinned_visible = false;
        s.settings.auto_hide_controls = true;
        s.settings.auto_hide_delay_sec = 0.0;
        s.last_chrome_visible = true;
        assert!(!s.should_show_chrome());
        assert!(s.poll_engine(), "poll_engine must report changed when chrome hides");

        // 3. Compact PiP viewport (520x310) clamps context menu & popovers cleanly inside bounds
        let mut pip_rt = Runtime::new(
            AppState::new(true, None, None),
            root_view,
            (520.0, 310.0),
            Env {
                system_dark: true,
                scale: 2.0,
            },
        );
        pip_rt.state.view_mode = ViewMode::Player;
        pip_rt.state.context_menu = Some(crate::state::ContextMenuPos { x: 500.0, y: 290.0 });
        pip_rt.frame(0.0);
        let (mx, my) = pip_rt.find("ctx-menu-panel").expect("clamped context menu mounted");
        assert!(mx > 0.0 && mx < 520.0 && my > 0.0 && my < 310.0);

        // 4. Queue remove button does NOT bubble to play the row
        let mut rt = headless_rt();
        let (qx, qy) = rt.find("ctrl-queue-toggle").expect("queue toggle");
        rt.pointer_down(qx, qy);
        rt.pointer_up(qx, qy);
        rt.frame(1.0 / 60.0);
        assert!(rt.state.queue_open);
        let initial_path = rt.state.current_path.clone();
        let (rx, ry) = rt.find("queue-remove-2").expect("queue remove btn");
        rt.pointer_down(rx, ry);
        rt.pointer_up(rx, ry);
        rt.frame(2.0 / 60.0);
        assert_eq!(rt.state.queue.len(), 2);
        assert_eq!(rt.state.current_path, initial_path);

        // 5. Scroll wheel over video stage adjusts volume smoothly
        let before_vol = rt.state.volume;
        let (sx, sy) = rt.find("player-stage-interact").expect("video stage");
        rt.wheel_event(WheelEvent::new(0.0, 32.0).at(sx, sy));
        rt.frame(3.0 / 60.0);
        assert!(rt.state.volume > before_vol, "wheel up should raise volume");

        // 6. Dark/Light App Icon selector updates AppIconStyle cleanly
        let (hx, hy) = rt.find("top-cone-home").expect("home cone btn");
        rt.pointer_down(hx, hy);
        rt.pointer_up(hx, hy);
        rt.frame(4.0 / 60.0);
        let (stx, sty) = rt.find("home-settings-btn").expect("settings btn");
        rt.pointer_down(stx, sty);
        rt.pointer_up(stx, sty);
        rt.frame(5.0 / 60.0);
        let (lx, ly) = rt.find("icon-opt-light").expect("light app icon card");
        rt.pointer_down(lx, ly);
        rt.pointer_up(lx, ly);
        rt.frame(6.0 / 60.0);
        assert_eq!(
            rt.state.settings.app_icon_style,
            crate::persistence::AppIconStyle::Light
        );
    }

    #[test]
    fn command_palette_opens_in_all_screens_and_drills_deep() {
        use rune::{Key, KeyEvent, Mods, Tx};

        let cmd_shift = Mods {
            cmd: true,
            shift: true,
            ..Mods::default()
        };
        let cmd_shift_p = KeyEvent {
            key: Key::Command('p'),
            mods: cmd_shift,
        };
        let cmd_shift_upper_p = KeyEvent {
            key: Key::Command('P'),
            mods: cmd_shift,
        };

        // 1. CMD+SHIFT+P opens and toggles Command Palette across EVERY view & modal
        let mut s = AppState::new(true, None, None);
        let mut tx = Tx::default();
        // Player view
        s.view_mode = ViewMode::Player;
        assert!(shortcuts::handle_key_capture(&mut s, &cmd_shift_p, &mut tx));
        assert!(s.command_palette.open);
        assert!(shortcuts::handle_key_capture(&mut s, &cmd_shift_upper_p, &mut tx));
        assert!(!s.command_palette.open);

        // Home Library view
        s.view_mode = ViewMode::Home;
        assert!(shortcuts::handle_key_capture(&mut s, &cmd_shift_p, &mut tx));
        assert!(s.command_palette.open);
        assert!(shortcuts::handle_key_capture(
            &mut s,
            &KeyEvent {
                key: Key::Escape,
                mods: Mods::default()
            },
            &mut tx
        ));
        assert!(!s.command_palette.open);

        // Inside Settings modal, Hotkeys modal, Open Stream modal, and Hidden UI
        for setup in [
            |st: &mut AppState| st.settings_open = true,
            |st: &mut AppState| st.hotkeys_open = true,
            |st: &mut AppState| st.open_stream_open = true,
            |st: &mut AppState| st.ui_hidden = true,
        ] {
            setup(&mut s);
            assert!(shortcuts::handle_key_capture(&mut s, &cmd_shift_p, &mut tx));
            assert!(s.command_palette.open);
            s.close_command_palette();
            s.settings_open = false;
            s.hotkeys_open = false;
            s.open_stream_open = false;
            s.ui_hidden = false;
        }

        // 2. Full interactive Rune Runtime test:
        //    Flow A: Cmd Palette -> "audio track" -> Enter -> "2" -> Enter selects Track #2!
        let mut rt = headless_rt();
        // Open Settings and explicitly focus Settings' search box FIRST, then open Command Palette over it!
        rt.state.settings_open = true;
        rt.invalidate();
        rt.frame(1.0 / 60.0);
        let (sx, sy) = rt
            .find("settings-search-input")
            .expect("settings search input mounted");
        rt.pointer_down(sx, sy);
        rt.pointer_up(sx, sy);
        rt.frame(1.5 / 60.0);
        rt.state.command_palette.open = true;
        rt.invalidate();
        rt.frame(2.0 / 60.0);
        assert!(rt.find("cmd-palette-panel").is_some());
        assert!(rt.find("cmd-palette-input").is_some());

        // Type "audio track" directly via keyboard events (proving modal focus trap steals focus from Settings!)
        for ch in "audio track".chars() {
            rt.key(KeyEvent {
                key: Key::Text(ch.to_string()),
                mods: Mods::default(),
            });
        }
        rt.frame(3.0 / 60.0);
        assert!(
            rt.state.settings_search.text.is_empty(),
            "typing in Command Palette must NOT leak into underlying Settings search"
        );
        assert_eq!(rt.state.command_palette.query.text, "audio track");
        let top = palette::visible_entries(&rt.state);
        assert!(
            matches!(
                top.first().map(|e| &e.kind),
                Some(palette::PaletteKind::Drill(palette::PaletteNodeId::AudioTrack))
            ),
            "expected Audio Track drill node at #1, got {:?}",
            top.first().map(|e| (&e.title, &e.breadcrumb))
        );

        // Press Enter -> drills into Audio › Audio Track
        rt.key(KeyEvent {
            key: Key::Enter,
            mods: Mods::default(),
        });
        rt.frame(4.0 / 60.0);
        assert_eq!(
            rt.state.command_palette.path,
            vec![
                palette::PaletteNodeId::Audio,
                palette::PaletteNodeId::AudioTrack
            ]
        );
        assert!(rt.state.command_palette.query.text.is_empty());

        // Type "2" -> Enter -> selects Audio Track #2 ("Japanese · Stereo FLAC")
        rt.key(KeyEvent {
            key: Key::Text("2".into()),
            mods: Mods::default(),
        });
        rt.frame(5.0 / 60.0);
        rt.key(KeyEvent {
            key: Key::Enter,
            mods: Mods::default(),
        });
        rt.frame(6.0 / 60.0);
        assert!(!rt.state.command_palette.open);
        assert!(!rt.state.audio_tracks[0].selected);
        assert!(
            rt.state.audio_tracks[1].selected,
            "expected audio track #2 to be selected"
        );

        // 3. Flow B: Cmd Palette -> "subtitle" -> Enter -> "color" -> Enter -> "silver" -> Enter!
        rt.state.command_palette.open = true;
        rt.invalidate();
        rt.frame(7.0 / 60.0);
        for ch in "subtitle".chars() {
            rt.key(KeyEvent {
                key: Key::Text(ch.to_string()),
                mods: Mods::default(),
            });
        }
        rt.frame(8.0 / 60.0);
        rt.key(KeyEvent {
            key: Key::Enter,
            mods: Mods::default(),
        });
        rt.frame(9.0 / 60.0);
        assert_eq!(
            rt.state.command_palette.path,
            vec![palette::PaletteNodeId::Subtitle]
        );

        for ch in "color".chars() {
            rt.key(KeyEvent {
                key: Key::Text(ch.to_string()),
                mods: Mods::default(),
            });
        }
        rt.frame(10.0 / 60.0);
        rt.key(KeyEvent {
            key: Key::Enter,
            mods: Mods::default(),
        });
        rt.frame(11.0 / 60.0);
        assert_eq!(
            rt.state.command_palette.path,
            vec![
                palette::PaletteNodeId::Subtitle,
                palette::PaletteNodeId::SubtitleColor
            ]
        );

        // Test Backspace pop when query is empty -> back to Subtitle, then drill back into Color
        rt.key(KeyEvent {
            key: Key::Backspace,
            mods: Mods::default(),
        });
        rt.frame(12.0 / 60.0);
        assert_eq!(
            rt.state.command_palette.path,
            vec![palette::PaletteNodeId::Subtitle]
        );
        for ch in "color".chars() {
            rt.key(KeyEvent {
                key: Key::Text(ch.to_string()),
                mods: Mods::default(),
            });
        }
        rt.frame(13.0 / 60.0);
        rt.key(KeyEvent {
            key: Key::Enter,
            mods: Mods::default(),
        });
        rt.frame(14.0 / 60.0);

        // Now type "silver" -> Enter -> applies Silver subtitle color!
        for ch in "silver".chars() {
            rt.key(KeyEvent {
                key: Key::Text(ch.to_string()),
                mods: Mods::default(),
            });
        }
        rt.frame(15.0 / 60.0);
        rt.key(KeyEvent {
            key: Key::Enter,
            mods: Mods::default(),
        });
        rt.frame(16.0 / 60.0);
        assert!(!rt.state.command_palette.open);
        assert_eq!(rt.state.settings.subtitle_color, "Silver");

        // 4. Flow C: Direct deep path search ("subtitle > color > gold") applies in one shot!
        rt.state.command_palette.open = true;
        rt.invalidate();
        rt.frame(17.0 / 60.0);
        for ch in "subtitle > color > gold".chars() {
            rt.key(KeyEvent {
                key: Key::Text(ch.to_string()),
                mods: Mods::default(),
            });
        }
        rt.frame(18.0 / 60.0);
        rt.key(KeyEvent {
            key: Key::Enter,
            mods: Mods::default(),
        });
        rt.frame(19.0 / 60.0);
        assert!(!rt.state.command_palette.open);
        assert_eq!(rt.state.settings.subtitle_color, "Gold");

        // 5. Flow D: Surfaces any setting from Settings (e.g., "avsamplebuffer" / "auhal", "theme")
        rt.state.command_palette.open = true;
        rt.invalidate();
        rt.frame(20.0 / 60.0);
        for ch in "auhal".chars() {
            rt.key(KeyEvent {
                key: Key::Text(ch.to_string()),
                mods: Mods::default(),
            });
        }
        rt.frame(21.0 / 60.0);
        rt.key(KeyEvent {
            key: Key::Enter,
            mods: Mods::default(),
        });
        rt.frame(22.0 / 60.0);
        assert_eq!(rt.state.settings.audio_output_module, "auhal");

        // 6. Flow E: Every app action (PiP, Library Sort, Grid/List, Queue Clear, Speed/Vol Step,
        //    EQ Preamp, Video Hue, Reset Video Transforms, Add to Playlist, Rescan) is triggerable!
        fn run_cmd(rt: &mut Runtime<AppState>, query: &str) {
            rt.state.command_palette.open = true;
            rt.state.command_palette.path.clear();
            rt.state.command_palette.query = rune::TextEdit::new("");
            rt.state.command_palette.selected = 0;
            rt.invalidate();
            rt.frame(1.0 / 60.0);
            for ch in query.chars() {
                rt.key(KeyEvent {
                    key: Key::Text(ch.to_string()),
                    mods: Mods::default(),
                });
            }
            rt.frame(1.0 / 60.0);
            rt.key(KeyEvent {
                key: Key::Enter,
                mods: Mods::default(),
            });
            rt.frame(1.0 / 60.0);
        }

        // Picture-in-Picture toggle (detaches floating PiP window & restores cleanly)
        assert!(!rt.state.pip_open);
        run_cmd(&mut rt, "enter picture-in-picture");
        assert!(rt.state.pip_open, "Floating PiP should activate via palette");
        run_cmd(&mut rt, "exit picture-in-picture");
        assert!(!rt.state.pip_open);

        // Library View Style (List) & Sort Order (Unwatched First)
        run_cmd(&mut rt, "list view");
        assert_eq!(rt.state.library_view_style, crate::state::LibraryViewStyle::List);
        run_cmd(&mut rt, "unwatched first");
        assert_eq!(rt.state.library_sort, crate::library::SortOrder::UnwatchedFirst);

        // Relative speed & volume steps
        let before_rate = rt.state.rate;
        run_cmd(&mut rt, "speed faster");
        assert!(rt.state.rate > before_rate);
        let before_vol = rt.state.volume;
        run_cmd(&mut rt, "volume up +5%");
        assert_eq!(rt.state.volume, before_vol + 5);

        // Equalizer preamp & video hue + full reset
        run_cmd(&mut rt, "equalizer preamp +6.0");
        assert!(rt.state.eq_enabled && (rt.state.eq_preamp - 6.0).abs() < 0.1);
        run_cmd(&mut rt, "video hue +45");
        assert!(rt.state.video_adjust.enabled && (rt.state.video_adjust.hue - 45.0).abs() < 1.0);
        run_cmd(&mut rt, "reset all video transforms");
        assert!(!rt.state.video_adjust.enabled && rt.state.video_rotate_deg == 0);

        // Queue controls: cycle repeat, toggle shuffle, clear queue
        run_cmd(&mut rt, "cycle repeat mode");
        assert_eq!(rt.state.repeat, crate::state::RepeatMode::All);
        run_cmd(&mut rt, "turn shuffle on");
        assert!(rt.state.shuffle);
        assert!(!rt.state.queue.is_empty());
        run_cmd(&mut rt, "clear entire queue");
        assert!(rt.state.queue.is_empty());

        // Browse current folder & add to playlist
        run_cmd(&mut rt, "browse current folder");
        assert!(rt.state.compact_library_open);
        run_cmd(&mut rt, "add current media to weekend watchlist");
        assert!(rt.state.store.playlists[0]
            .items
            .iter()
            .any(|p| Some(p.as_str()) == rt.state.current_path.as_deref()));
    }

    #[test]
    fn real_bundled_libvlc_decodes_test_media() {
        use std::process::Command;
        use std::time::{Duration, Instant};

        // Ensure staged vendor/vlc exists
        let vlc_dir = vlc::loader::discover_vlc_runtime_dir().expect("discover staged VLC runtime");
        assert!(vlc_dir.join("libvlc.dylib").exists());

        // Generate a tiny 1.5s test video with tone audio via ffmpeg
        let tmp_vid = std::env::temp_dir().join("ansuz_smoke_test.mp4");
        let status = Command::new("ffmpeg")
            .args([
                "-y",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc=duration=3.0:size=320x180:rate=24",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=3.0",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                "-c:a",
                "aac",
                tmp_vid.to_str().unwrap(),
            ])
            .status()
            .expect("ffmpeg available");
        assert!(status.success(), "ffmpeg failed to generate smoke clip");

        let handle = vlc::engine::spawn_libvlc_engine(
            "avsamplebuffer",
            None,
            vlc::SharedWaker::default(),
        )
        .expect("spawn real libVLC 4 engine with avsamplebuffer");
        handle.send(vlc::EngineCommand::SetMute(true));
        handle.send(vlc::EngineCommand::Open {
            source: vlc::MediaSource::File(tmp_vid.clone()),
            start_time_ms: None,
        });

        let deadline = Instant::now() + Duration::from_secs(10);
        let mut saw_ready = false;
        let mut saw_playing = false;
        let mut saw_dims = false;
        while Instant::now() < deadline {
            for ev in handle.drain_events() {
                match ev {
                    vlc::EngineEvent::Ready { vlc_version, .. } => {
                        assert!(vlc_version.starts_with('4'), "expected VLC 4, got {vlc_version}");
                        saw_ready = true;
                    }
                    vlc::EngineEvent::VideoDimensionsChanged { width, height } => {
                        assert_eq!((width, height), (320, 180));
                        saw_dims = true;
                    }
                    vlc::EngineEvent::StatusChanged(PlaybackStatus::Playing) => {
                        saw_playing = true;
                    }
                    _ => {}
                }
            }
            if saw_ready && saw_playing && saw_dims {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }

        // Exercise live controls on real libVLC player before clean teardown
        handle.send(vlc::EngineCommand::SetVolume(125));
        handle.send(vlc::EngineCommand::SetRate(1.5));
        handle.send(vlc::EngineCommand::SetSubDelayMs(150));
        handle.send(vlc::EngineCommand::SetEqualizer {
            enabled: true,
            preamp: 1.5,
            bands: [3.0, 2.0, 1.0, 0.0, 0.0, 1.0, 2.0, 2.0, 1.0, 0.0],
        });
        std::thread::sleep(Duration::from_millis(120));
        handle.send(vlc::EngineCommand::Stop);
        drop(handle);
        let _ = std::fs::remove_file(&tmp_vid);

        assert!(saw_ready, "libVLC did not emit Ready event");
        assert!(saw_playing, "libVLC did not enter Playing state");
        assert!(saw_dims, "libVLC did not deliver vmem video dimensions");
    }

    #[test]
    fn per_video_prefs_preserved_on_reopen_replay_and_restart() {
        use std::time::{Duration, Instant};

        fn pump_engine(s: &mut AppState, timeout_ms: u64) {
            let deadline = Instant::now() + Duration::from_millis(timeout_ms);
            while Instant::now() < deadline {
                s.poll_engine();
                std::thread::sleep(Duration::from_millis(12));
            }
            s.poll_engine();
        }

        let mut rt = headless_rt();
        let vid_a = PathBuf::from("/demo/Movies/Dune_Part_Two_4K_HDR.mkv");
        let vid_b = PathBuf::from("/demo/S01/The_Wand_S01E06.mp4");

        // 1. Open Video A and customize EVERY single per-video & playback setting
        rt.state.open_paths(std::slice::from_ref(&vid_a));
        pump_engine(&mut rt.state, 120);

        // Save an in-progress resume timestamp (>10s) to also ensure reopen doesn't clobber it
        rt.state.time_ms = 3_120_000;
        rt.state.duration_ms = 9_970_000;
        rt.state.record_resume_progress();

        // Tracks & output device
        rt.state.select_audio_track(Some("a1".into()));
        rt.state.select_subtitle_track(Some("s1".into()));
        rt.state.select_audio_device("airpods-pro".into());
        // Volume, EQ, delays, speed, A-B loop
        rt.state.set_volume(155, None);
        rt.state.apply_eq_preset("Cinema");
        rt.state.eq_preamp = 3.5;
        rt.state.eq_bands[0] = 6.0;
        rt.state.save_equalizer();
        rt.state.set_sub_delay_ms(250, None);
        rt.state.set_audio_delay_ms(-100, None);
        rt.state.set_rate(1.25, None);
        rt.state.time_ms = 15_000;
        rt.state.set_ab_loop_a();
        rt.state.time_ms = 45_000;
        rt.state.set_ab_loop_b();
        // Subtitle appearance
        rt.state.set_subtitle_color("Silver");
        rt.state.set_sub_scale(1.35);
        rt.state.set_subtitle_outline_thickness("Thick");
        rt.state.set_subtitle_bg_opacity(50);
        rt.state.set_subtitle_bold(true);
        // Video framing & picture filters
        rt.state.set_video_fit(crate::state::VideoFitMode::Fill);
        rt.state.set_video_flip(crate::state::VideoFlip::Horizontal);
        rt.state.set_video_rotate_deg(90);
        rt.state.set_aspect_ratio("21:9");
        rt.state.set_crop_ratio("16:9");
        rt.state.video_adjust.enabled = true;
        rt.state.video_adjust.brightness = 1.2;
        rt.state.video_adjust.contrast = 1.15;
        rt.state.video_adjust.saturation = 1.3;
        rt.state.video_adjust.gamma = 1.1;
        rt.state.video_adjust.hue = 15.0;
        rt.state.save_video_adjust();
        // Global playback modes
        rt.state.set_repeat_mode(crate::state::RepeatMode::All);
        rt.state.set_shuffle(true);
        pump_engine(&mut rt.state, 120);

        // Verify persisted JSON round-trips cleanly (simulating quit + relaunch!)
        let settings_json = serde_json::to_string(&rt.state.settings).unwrap();
        let store_json = serde_json::to_string(&rt.state.store).unwrap();
        let reloaded_settings: AppSettings = serde_json::from_str(&settings_json).unwrap();
        let reloaded_store: crate::persistence::PersistedLibrary =
            serde_json::from_str(&store_json).unwrap();

        // 2. Switch to Video B (brand new, no saved prefs) — Video A's overrides must NOT leak!
        rt.state.open_paths(std::slice::from_ref(&vid_b));
        pump_engine(&mut rt.state, 120);
        assert_eq!(rt.state.sub_delay_ms, 0);
        assert_eq!(rt.state.audio_delay_ms, 0);
        assert_eq!(rt.state.volume, 100);
        assert!(!rt.state.eq_enabled);
        assert!(rt.state.ab_loop_a.is_none() && rt.state.ab_loop_b.is_none());
        assert_eq!(rt.state.aspect_ratio, "Default");
        assert_eq!(rt.state.crop_ratio, "Default");
        assert_eq!(rt.state.video_rotate_deg, 0);
        assert!(!rt.state.video_adjust.enabled);
        // Video B inherits the user's updated global subtitle appearance
        assert_eq!(rt.state.settings.subtitle_color, "Silver");
        assert!((rt.state.sub_scale - 1.35).abs() < 0.02);

        // Now customize Video B to Yellow + 100% so Video A and Video B diverge
        rt.state.set_subtitle_color("Yellow");
        rt.state.set_sub_scale(1.0);

        // 3. Reopen Video A in the SAME session — EVERY Video A setting must restore!
        rt.state.open_paths(std::slice::from_ref(&vid_a));
        pump_engine(&mut rt.state, 160);
        assert!(rt.state.audio_tracks.iter().any(|t| t.id == "a1" && t.selected));
        assert!(rt.state.subtitle_tracks.iter().any(|t| t.id == "s1" && t.selected));
        assert_eq!(rt.state.active_audio_device.as_deref(), Some("airpods-pro"));
        assert_eq!(rt.state.volume, 155);
        assert!(rt.state.eq_enabled && rt.state.eq_preset == "Cinema");
        assert!((rt.state.eq_preamp - 3.5).abs() < 0.05);
        assert!((rt.state.eq_bands[0] - 6.0).abs() < 0.05);
        assert_eq!(rt.state.ab_loop_a, Some(15_000));
        assert_eq!(rt.state.ab_loop_b, Some(45_000));
        assert_eq!(rt.state.settings.subtitle_color, "Silver");
        assert!((rt.state.sub_scale - 1.35).abs() < 0.02);
        assert_eq!(rt.state.settings.subtitle_outline_thickness, "Thick");
        assert_eq!(rt.state.settings.subtitle_bg_opacity, 50);
        assert!(rt.state.settings.subtitle_bold);
        assert_eq!(rt.state.sub_delay_ms, 250);
        assert_eq!(rt.state.audio_delay_ms, -100);
        assert!((rt.state.rate - 1.25).abs() < 0.02);
        assert_eq!(rt.state.video_fit, crate::state::VideoFitMode::Fill);
        assert_eq!(rt.state.video_flip, crate::state::VideoFlip::Horizontal);
        assert_eq!(rt.state.video_rotate_deg, 90);
        assert_eq!(rt.state.aspect_ratio, "21:9");
        assert_eq!(rt.state.crop_ratio, "16:9");
        assert!(rt.state.video_adjust.enabled);
        assert!((rt.state.video_adjust.brightness - 1.2).abs() < 0.02);
        assert!((rt.state.video_adjust.hue - 15.0).abs() < 0.1);
        // Resume timestamp must NOT have been clobbered to 0 on reopen!
        assert_eq!(
            rt.state
                .store
                .resume_map
                .get(vid_a.to_str().unwrap())
                .map(|r| r.position_ms),
            Some(3_120_000)
        );

        // 4. Simulate full Quit & Relaunch into a brand-new AppState with reloaded JSON stores
        let mut restarted = AppState::new(true, None, None);
        restarted.settings = reloaded_settings;
        restarted.repeat = crate::state::RepeatMode::from_str(&restarted.settings.repeat_mode);
        restarted.shuffle = restarted.settings.shuffle;
        restarted.global_subtitle_defaults =
            crate::persistence::SubtitleAppearance::from_settings(&restarted.settings);
        restarted.sub_scale = restarted.settings.subtitle_scale;
        restarted.store = reloaded_store;

        assert_eq!(restarted.repeat, crate::state::RepeatMode::All);
        assert!(restarted.shuffle);

        restarted.open_paths(std::slice::from_ref(&vid_a));
        pump_engine(&mut restarted, 160);
        assert!(restarted.audio_tracks.iter().any(|t| t.id == "a1" && t.selected));
        assert!(restarted.subtitle_tracks.iter().any(|t| t.id == "s1" && t.selected));
        assert_eq!(restarted.active_audio_device.as_deref(), Some("airpods-pro"));
        assert_eq!(restarted.volume, 155);
        assert!(restarted.eq_enabled && restarted.eq_preset == "Cinema");
        assert!((restarted.eq_preamp - 3.5).abs() < 0.05);
        assert_eq!(restarted.ab_loop_a, Some(15_000));
        assert_eq!(restarted.ab_loop_b, Some(45_000));
        assert_eq!(restarted.settings.subtitle_color, "Silver");
        assert!((restarted.sub_scale - 1.35).abs() < 0.02);
        assert_eq!(restarted.settings.subtitle_outline_thickness, "Thick");
        assert_eq!(restarted.settings.subtitle_bg_opacity, 50);
        assert!(restarted.settings.subtitle_bold);
        assert_eq!(restarted.sub_delay_ms, 250);
        assert_eq!(restarted.audio_delay_ms, -100);
        assert_eq!(restarted.video_fit, crate::state::VideoFitMode::Fill);
        assert_eq!(restarted.video_flip, crate::state::VideoFlip::Horizontal);
        assert_eq!(restarted.video_rotate_deg, 90);
        assert_eq!(restarted.aspect_ratio, "21:9");
        assert_eq!(restarted.crop_ratio, "16:9");
        assert!(restarted.video_adjust.enabled);
        assert!((restarted.video_adjust.contrast - 1.15).abs() < 0.02);

        // 5. Explicit Subtitle OFF & Video Track OFF must survive stop + replay!
        restarted.select_subtitle_track(None);
        restarted.select_video_track(None);
        pump_engine(&mut restarted, 100);
        assert!(!restarted.subtitle_tracks.iter().any(|t| t.selected));
        assert!(!restarted.video_tracks.iter().any(|t| t.selected));

        restarted.stop_playback();
        restarted.toggle_play_pause(); // replays from queue
        pump_engine(&mut restarted, 160);
        assert!(restarted.audio_tracks.iter().any(|t| t.id == "a1" && t.selected));
        assert!(!restarted.subtitle_tracks.iter().any(|t| t.selected));
        assert!(!restarted.video_tracks.iter().any(|t| t.selected));

        // 6. Command Palette "Reset Saved Settings for Current Video" clears media_prefs cleanly
        rt.state.command_palette.open = true;
        rt.state.command_palette.path.clear();
        rt.state.command_palette.query = rune::TextEdit::new("reset saved settings for current video");
        rt.state.command_palette.selected = 0;
        rt.invalidate();
        rt.frame(0.0);
        rt.key(rune::KeyEvent {
            key: rune::Key::Enter,
            mods: rune::Mods::default(),
        });
        rt.frame(0.0);
        assert!(
            rt.state.lookup_media_prefs(vid_a.to_str().unwrap()).is_none(),
            "Reset Saved Settings command should clear current video media_prefs"
        );
    }

    #[test]
    fn real_libvlc_restores_tracks_and_keeps_them_on_live_subtitle_color_change() {
        use std::process::Command;
        use std::time::{Duration, Instant};

        let tmp_dir = std::env::temp_dir().join("ansuz_multitrack_test");
        let _ = std::fs::create_dir_all(&tmp_dir);
        let mkv = tmp_dir.join("multi.mkv");
        let srt1 = tmp_dir.join("en.srt");
        let srt2 = tmp_dir.join("es.srt");
        std::fs::write(&srt1, "1\n00:00:00,000 --> 00:00:04,000\nEnglish line\n").unwrap();
        std::fs::write(&srt2, "1\n00:00:00,000 --> 00:00:04,000\nLinea en espanol\n").unwrap();

        let status = Command::new("ffmpeg")
            .args([
                "-y",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "color=c=black:s=320x180:d=4",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=4",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=660:duration=4",
                "-i",
                srt1.to_str().unwrap(),
                "-i",
                srt2.to_str().unwrap(),
                "-map",
                "0:v",
                "-map",
                "1:a",
                "-map",
                "2:a",
                "-map",
                "3:s",
                "-map",
                "4:s",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                "-c:a",
                "aac",
                "-c:s",
                "srt",
                "-metadata:s:a:0",
                "language=eng",
                "-metadata:s:a:1",
                "language=jpn",
                "-metadata:s:s:0",
                "language=eng",
                "-metadata:s:s:1",
                "language=spa",
                mkv.to_str().unwrap(),
            ])
            .status()
            .expect("ffmpeg available");
        assert!(status.success(), "ffmpeg failed to create multi-track mkv");

        // Run AppState backed by the REAL bundled libVLC 4.0 engine!
        let mut state = AppState::new(true, None, None);
        state.engine = vlc::engine::spawn_libvlc_engine(
            "avsamplebuffer",
            None,
            vlc::SharedWaker::default(),
        )
        .expect("spawn real libVLC 4 engine");
        state.muted = true;
        state.engine.send(vlc::EngineCommand::SetMute(true));

        let wait_until = |st: &mut AppState, pred: &dyn Fn(&AppState) -> bool| -> bool {
            let deadline = Instant::now() + Duration::from_secs(8);
            while Instant::now() < deadline {
                st.poll_engine();
                if pred(st) {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(40));
            }
            false
        };

        // 1. Open multi-track MKV, wait for >=2 audio tracks & >=2 subtitle tracks
        state.open_paths(std::slice::from_ref(&mkv));
        assert!(
            wait_until(&mut state, &|s| s.audio_tracks.len() >= 2 && s.subtitle_tracks.len() >= 2),
            "expected >=2 audio & >=2 subtitle tracks from real libVLC"
        );

        let target_audio = state.audio_tracks[1].id.clone();
        let target_sub = state.subtitle_tracks[1].id.clone();

        // 2. Select Audio Track #2 and Subtitle Track #2, then change Subtitle Color live!
        state.select_audio_track(Some(target_audio.clone()));
        state.select_subtitle_track(Some(target_sub.clone()));
        assert!(
            wait_until(&mut state, &|s| {
                s.audio_tracks.iter().any(|t| t.id == target_audio && t.selected)
                    && s.subtitle_tracks.iter().any(|t| t.id == target_sub && t.selected)
            }),
            "real libVLC should select target audio & subtitle tracks"
        );

        // Changing subtitle color live MUST NOT reset the selected tracks!
        state.set_subtitle_color("Silver");
        std::thread::sleep(Duration::from_millis(300));
        state.poll_engine();
        assert!(
            state.audio_tracks.iter().any(|t| t.id == target_audio && t.selected),
            "Live subtitle color change must NOT reset audio track (status={:?}, target={}, tracks={:?})",
            state.status,
            target_audio,
            state.audio_tracks
        );
        assert!(
            state.subtitle_tracks.iter().any(|t| t.id == target_sub && t.selected),
            "Live subtitle color change must NOT reset subtitle track"
        );

        // 3. Reopen the SAME file from scratch — real libVLC must auto-restore Track #2 & Track #2!
        state.stop_playback();
        std::thread::sleep(Duration::from_millis(150));
        state.poll_engine();
        state.open_paths(std::slice::from_ref(&mkv));
        assert!(
            wait_until(&mut state, &|s| {
                s.audio_tracks.iter().any(|t| t.id == target_audio && t.selected)
                    && s.subtitle_tracks.iter().any(|t| t.id == target_sub && t.selected)
            }),
            "Reopening multi-track MKV on real libVLC must restore saved audio & subtitle tracks"
        );
        assert_eq!(state.settings.subtitle_color, "Silver");

        state.engine.send(vlc::EngineCommand::Stop);
        drop(state);
        let _ = std::fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn osd_arms_keyed_wake_and_disappears_without_pointer_move() {
        use std::time::{Duration, Instant};

        let mut rt = headless_rt();
        rt.poll = Some(poll);
        rt.state.live_timers = true;
        rt.state.status = PlaybackStatus::Paused;
        rt.state.show_osd("Volume 120%", Some("↑"));
        rt.invalidate();
        rt.frame(1.0 / 60.0);

        assert!(rt.find("player-osd-pill").is_some(), "OSD pill should be mounted");
        assert!(
            rt.wake_deadline().is_some(),
            "active OSD must arm a Rune keyed wake so it dismisses without mouse movement"
        );

        // Simulate OSD_TIMEOUT elapsing with ZERO pointer movement
        rt.state.osd.as_mut().unwrap().shown_at =
            Instant::now() - crate::state::OSD_TIMEOUT - Duration::from_millis(50);
        rt.frame(1.7);

        assert!(rt.state.osd.is_none(), "expired OSD must clear automatically");
        assert!(
            rt.find("player-osd-pill").is_none(),
            "OSD pill must unmount without requiring pointer motion"
        );
        assert!(
            rt.wake_deadline().is_none(),
            "OSD wake should cancel once OSD is dismissed"
        );
    }

    #[test]
    fn fullscreen_hides_cursor_on_idle_and_keeps_hidden_on_keyboard_osd() {
        use rune::{Cursor, Key, KeyEvent, Mods, Tx, WindowPlacement};
        use std::time::{Duration, Instant};

        let mut rt = headless_rt();
        rt.poll = Some(poll);
        rt.state.live_timers = true;
        rt.state.controls_pinned_visible = false;
        rt.state.status = PlaybackStatus::Playing;
        rt.state.pointer_in_top_bar = true; // Simulate having just clicked top-bar fullscreen btn

        // Entering fullscreen clears stale top-bar hover and arms auto-hide timer
        let placement = WindowPlacement {
            position: (0, 0),
            content_position: (0, 0),
            content_size: (2560, 1600),
            scale: 2.0,
            maximized: false,
            minimized: false,
            full_screen: true,
            restore: None,
            display: Some(((0, 0), (2560, 1600))),
            work_area: Some(((0, 0), (2560, 1600))),
        };
        assert!(rt.state.on_window_placement_changed(placement));
        assert!(!rt.state.pointer_in_chrome());

        rt.pointer_move(640.0, 400.0);
        rt.frame(1.0 / 60.0);
        assert!(rt.state.should_show_chrome());
        assert!(!rt.state.should_hide_cursor());
        assert!(rt.wake_deadline().is_some(), "auto-hide wake must be armed in fullscreen");

        // Advance past auto_hide_delay_sec with NO pointer motion -> chrome AND cursor hide
        rt.state.last_pointer_move = Instant::now() - Duration::from_secs(4);
        rt.frame(3.0);
        assert!(!rt.state.should_show_chrome());
        assert!(rt.state.should_hide_cursor());
        assert!(rt.state.last_cursor_hidden);
        assert_eq!(rt.cursor(), Cursor::Hidden);

        // Pressing Volume Up via keyboard shows OSD WITHOUT unhiding the fullscreen cursor
        let mut tx = Tx::default();
        assert!(shortcuts::handle_key_capture(
            &mut rt.state,
            &KeyEvent {
                key: Key::Up,
                mods: Mods::default()
            },
            &mut tx
        ));
        rt.invalidate();
        rt.frame(3.1);
        assert!(rt.state.osd.is_some());
        assert!(rt.state.should_hide_cursor(), "keyboard OSD must not unhide fullscreen cursor");
        assert_eq!(rt.cursor(), Cursor::Hidden);

        // Moving the mouse immediately restores cursor & chrome
        rt.pointer_move(660.0, 410.0);
        rt.frame(3.2);
        assert!(rt.state.should_show_chrome());
        assert!(!rt.state.should_hide_cursor());
        assert_ne!(rt.cursor(), Cursor::Hidden);

        // Cmd+Shift+H (ui_hidden) hides controls ONLY — it must NOT hide the cursor immediately
        // in fullscreen or at all in windowed mode!
        rt.state.toggle_ui_hidden();
        rt.invalidate();
        rt.frame(3.3);
        assert!(!rt.state.should_show_chrome(), "Cmd+Shift+H hides player chrome");
        assert!(
            !rt.state.should_hide_cursor(),
            "Cmd+Shift+H must NOT immediately hide the cursor while pointer is active"
        );
        assert_ne!(rt.cursor(), Cursor::Hidden);
        assert!(
            rt.wake_deadline().is_some(),
            "fullscreen cursor idle wake must still arm even while ui_hidden is active"
        );

        // After idle delay in fullscreen while ui_hidden is active, cursor hides cleanly
        rt.state.last_pointer_move = Instant::now() - Duration::from_secs(4);
        rt.frame(6.5);
        assert!(rt.state.should_hide_cursor());
        assert_eq!(rt.cursor(), Cursor::Hidden);

        // Moving mouse in fullscreen while ui_hidden is active reveals cursor without revealing chrome
        rt.pointer_move(670.0, 420.0);
        rt.frame(6.6);
        assert!(!rt.state.should_show_chrome(), "chrome stays hidden under Cmd+Shift+H");
        assert!(!rt.state.should_hide_cursor(), "mouse movement restores cursor under Cmd+Shift+H");
        assert_ne!(rt.cursor(), Cursor::Hidden);

        // Leaving fullscreen keeps cursor visible even while ui_hidden is true and pointer is idle
        let windowed = WindowPlacement {
            full_screen: false,
            ..placement
        };
        rt.state.on_window_placement_changed(windowed);
        rt.state.last_pointer_move = Instant::now() - Duration::from_secs(10);
        rt.frame(10.0);
        assert!(!rt.state.should_show_chrome(), "chrome still hidden under Cmd+Shift+H");
        assert!(
            !rt.state.should_hide_cursor(),
            "windowed mode must never hide cursor even when controls are hidden via Cmd+Shift+H"
        );
        assert_ne!(rt.cursor(), Cursor::Hidden);
    }

    #[test]
    fn shared_cone_volume_works_in_bottom_bar_and_inspector_audio_tab() {
        let mut rt = headless_rt();
        rt.state.inspector_tab = Some(InspectorTab::Audio);
        rt.invalidate();
        rt.frame(1.0 / 60.0);

        // Both bottom bar and Inspector Audio tab mount the shared cone slider
        assert!(rt.find("ctrl-volume-cone").is_some());
        let (ix, iy) = rt
            .find("insp-volume-cone")
            .expect("Audio inspector tab must mount the shared cone volume slider");
        assert!(rt.find("insp-mute-btn").is_some());

        // Dragging the inspector cone slider updates volume into boost range
        rt.pointer_down(ix + 70.0, iy);
        rt.pointer_move(ix + 95.0, iy);
        rt.pointer_up(ix + 95.0, iy);
        rt.frame(2.0 / 60.0);
        assert!(
            rt.state.volume >= 140 && rt.state.volume <= 200,
            "dragging right side of inspector cone should raise volume, got {}",
            rt.state.volume
        );

        // Clicking the inspector mute button toggles mute
        let (mx, my) = rt.find("insp-mute-btn").expect("inspector mute btn");
        rt.pointer_down(mx, my);
        rt.pointer_up(mx, my);
        rt.frame(3.0 / 60.0);
        assert!(rt.state.muted);
    }

    #[test]
    fn pip_detaches_floating_shared_window_and_restores_cleanly() {
        let spec = AppSpec {
            poll: Some(poll),
            ..AppSpec::new("Ansuz", (1280.0, 800.0), || AppState::new(true, None, None), root_view)
        };
        let app = App::new(spec).on_key_capture(shortcuts::handle_key_capture);
        let mut rt = app.headless_runtime((1280.0, 800.0), Env { system_dark: true, scale: 2.0 });
        rt.state.view_mode = ViewMode::Player;
        rt.invalidate();
        rt.frame(0.0);

        assert!(!rt.state.pip_open);
        assert!(rt.shared_window_keys().is_empty());

        // Click the top-bar PiP button -> opens detached floating PiP window instead of resizing main
        let (px, py) = rt.find("top-pip-btn").expect("top bar PiP button");
        rt.pointer_down(px, py);
        rt.pointer_up(px, py);
        rt.frame(1.0 / 60.0);

        assert!(rt.state.pip_open, "PiP mode should be active");
        assert!(
            rt.shared_window_keys()
                .contains(&crate::ui::pip::PIP_WINDOW_KEY),
            "clicking PiP must open a dedicated detached PiP window, got {:?}",
            rt.shared_window_keys()
        );
        assert!(
            rt.find("player-pip-placeholder").is_some(),
            "main window should display Picture-in-Picture placeholder while detached"
        );

        // Click "Return Video to Window" -> exits PiP and restores video into main window
        let (rx, ry) = rt
            .find("player-pip-return-btn")
            .expect("return-to-window button mounted");
        rt.pointer_down(rx, ry);
        rt.pointer_up(rx, ry);
        rt.frame(2.0 / 60.0);

        assert!(!rt.state.pip_open, "PiP mode should exit cleanly");
        assert!(rt.find("player-pip-placeholder").is_none());
        assert!(
            rt.shared_window_keys().is_empty(),
            "closing PiP must remove the detached shared window"
        );
    }

    #[test]
    fn shared_waker_delivers_wakes_after_late_binding() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::Arc;

        let slot = vlc::SharedWaker::new(None);
        let hits = Arc::new(AtomicUsize::new(0));
        let hits_clone = Arc::clone(&hits);
        slot.wake();
        assert_eq!(hits.load(Ordering::Relaxed), 0);

        slot.set(Arc::new(move || {
            hits_clone.fetch_add(1, Ordering::Relaxed);
        }));
        slot.wake();
        slot.wake();
        assert_eq!(hits.load(Ordering::Relaxed), 2);
    }
}
