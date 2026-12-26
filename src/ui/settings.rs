use rune::{
    col, el, icon, row, text, text_input, Color, Cursor, Cx, El, ScrollSpec, TextEdit, TextStyle,
    Tx,
};

use crate::icons;
use crate::macos_icon;
use crate::persistence::{AppIconStyle, SubtitleAutoDetect, SUBTITLE_COLOR_PRESETS};
use crate::state::{AppState, SettingsCategory};
use crate::theme::{ThemeMode, VlcTokens, ACCENT_PRESETS};
use crate::ui::inspector::rect_switch_visual;
use crate::ui::player::open_folder_dialog;

/// Rebuilt 12-category Settings modal matching Juxtopposed's `13_settings_new_1100s.jpg`:
/// Searchable nav (`App`, `Media`, `System`), inline `(i)` tooltips, plain-English dropdowns,
/// rectangular ON/OFF toggles, Theme/Accent/Icon customizer, and inline collapsible Advanced Options.
pub fn settings_modal(s: &AppState, cx: &Cx<AppState>, t: &VlcTokens) -> El {
    let (win_w, _) = cx.window_size();
    let nav_w = if win_w < 740.0 { 168.0 } else { 212.0 };

    let backdrop = el()
        .key("settings-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(t.chrome_scrim)
        .on_press(|s: &mut AppState| s.settings_open = false);

    let search = row()
        .w_full()
        .h(30.0)
        .px(8.0)
        .gap(6.0)
        .items_center()
        .radius(t.r_sm)
        .fill(t.canvas)
        .border(1.0, t.border)
        .child(icon(&icons::SEARCH, 13.0).color(t.text_muted))
        .child(
            text_input(&s.settings_search, TextStyle::new(12.0, 400.0))
                .key("settings-search-input")
                .label("Search settings")
                .placeholder("Search settings…", t.text_muted)
                .color(t.text)
                .grow(1.0)
                .min_w(0.0)
                .on_edit(|s: &mut AppState| &mut s.settings_search),
        )
        .child(if !s.settings_search.text.is_empty() {
            el().key("settings-search-clear")
                .role("button")
                .label("Clear settings search")
                .focusable(true)
                .size(18.0, 18.0)
                .center()
                .radius(3.0)
                .hover(t.surface_hover)
                .cursor(Cursor::Pointer)
                .on_press(|s: &mut AppState| s.settings_search = TextEdit::new(""))
                .child(icon(&icons::CLOSE, 10.0).color(t.text_muted))
        } else {
            el()
        });

    let q = s.settings_search.text.trim().to_ascii_lowercase();
    let any_match = SettingsCategory::ALL.iter().any(|c| c.matches_query(&q));
    let displayed_cat = if s.settings_category.matches_query(&q) {
        s.settings_category
    } else {
        SettingsCategory::ALL
            .iter()
            .copied()
            .find(|c| c.matches_query(&q))
            .unwrap_or(s.settings_category)
    };

    let mut left_nav = col()
        .w(nav_w)
        .h_full()
        .padding(12.0)
        .gap(8.0)
        .fill(t.surface)
        .border_sides([0.0, 1.0, 0.0, 0.0], t.border_subtle)
        .child(search);

    let mut nav_scroll = col()
        .key("settings-nav-scroll")
        .grow(1.0)
        .min_h(0.0)
        .w_full()
        .scroll(ScrollSpec::default())
        .gap(12.0);

    if any_match {
        if let Some(g) = nav_group("App", SettingsCategory::APP, displayed_cat, &q, t) {
            nav_scroll = nav_scroll.child(g);
        }
        if let Some(g) = nav_group("Media", SettingsCategory::MEDIA, displayed_cat, &q, t) {
            nav_scroll = nav_scroll.child(g);
        }
        if let Some(g) = nav_group("System", SettingsCategory::SYSTEM, displayed_cat, &q, t) {
            nav_scroll = nav_scroll.child(g);
        }
    } else {
        nav_scroll = nav_scroll.child(
            text(format!("No settings matching \"{}\"", s.settings_search.text.trim()))
                .font(TextStyle::new(11.5, 400.0))
                .color(t.text_muted)
                .px(6.0)
                .wrap(),
        );
    }

    left_nav = left_nav.child(nav_scroll);

    let header = row()
        .w_full()
        .h(46.0)
        .px(20.0)
        .items_center()
        .justify_between()
        .border_sides([0.0, 0.0, 1.0, 0.0], t.border_subtle)
        .child(
            text(format!("{} Settings", displayed_cat.label()))
                .font(TextStyle::new(14.5, 600.0))
                .color(t.text),
        )
        .child(
            el().key("settings-close-btn")
                .role("button")
                .label("Close settings")
                .focusable(true)
                .size(26.0, 26.0)
                .center()
                .radius(t.r_sm)
                .hover(t.surface_hover)
                .cursor(Cursor::Pointer)
                .on_press(|s: &mut AppState| s.settings_open = false)
                .child(icon(&icons::CLOSE, 14.0).color(t.text_secondary)),
        );

    let body = category_body(s, displayed_cat, t);

    let right_pane = col()
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .fill(t.canvas)
        .child(header)
        .child(
            col()
                .key("settings-body-scroll")
                .grow(1.0)
                .min_h(0.0)
                .w_full()
                .scroll(ScrollSpec::default())
                .padding(20.0)
                .gap(16.0)
                .child(body),
        );

    let dialog = row()
        .key("settings-modal-panel")
        .w(820.0)
        .h(580.0)
        .max_w_full()
        .max_h_full()
        .radius(t.r_lg)
        .fill(t.surface)
        .border(1.0, t.border)
        .clip_soft(0.0)
        .on_press(|_: &mut AppState| {})
        .child(left_nav)
        .child(right_pane);

    el().key("settings-modal-root")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .padding(24.0)
        .child(backdrop)
        .child(dialog)
}

fn nav_group(
    heading: &str,
    cats: &[SettingsCategory],
    active: SettingsCategory,
    query: &str,
    t: &VlcTokens,
) -> Option<El> {
    let matched: Vec<SettingsCategory> = cats
        .iter()
        .copied()
        .filter(|cat| cat.matches_query(query))
        .collect();
    if matched.is_empty() {
        return None;
    }

    let mut g = col().w_full().gap(2.0).child(
        text(heading)
            .font(TextStyle::new(10.5, 600.0))
            .color(t.text_muted)
            .px(8.0)
            .pb(2.0),
    );
    for cat in matched {
        let on = cat == active;
        g = g.child(
            row()
                .key(format!("set-cat-{}", cat.label()))
                .role("button")
                .label(cat.label())
                .focusable(true)
                .w_full()
                .h(30.0)
                .px(10.0)
                .items_center()
                .radius(t.r_sm)
                .fill(if on {
                    t.accent_soft
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.surface_hover)
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut AppState| {
                    s.settings_category = cat;
                    s.settings_advanced_open = false;
                })
                .child(
                    text(cat.label())
                        .font(TextStyle::new(12.5, if on { 600.0 } else { 400.0 }))
                        .color(if on { t.accent } else { t.text_secondary }),
                ),
        );
    }
    Some(g)
}

fn category_body(s: &AppState, cat: SettingsCategory, t: &VlcTokens) -> El {
    let (basic, advanced) = match cat {
        SettingsCategory::General => {
            let theme_row = row().gap(6.0).children(
                [
                    ("Dark", ThemeMode::Dark),
                    ("Light", ThemeMode::Light),
                    ("System", ThemeMode::System),
                ]
                .into_iter()
                .map(|(lbl, mode)| {
                    let on = s.settings.theme_mode == mode;
                    seg_chip(lbl, on, t).on_press(move |s: &mut AppState, tx: &mut Tx| {
                        s.set_theme_mode(mode, tx);
                    })
                }),
            );

            let mut swatches = row().gap(8.0).items_center();
            for preset in ACCENT_PRESETS {
                let hex = preset.hex;
                let on = s.settings.accent_hex.eq_ignore_ascii_case(hex);
                swatches = swatches.child(
                    el().key(format!("accent-{}", preset.id))
                        .role("button")
                        .label(preset.label)
                        .focusable(true)
                        .size(24.0, 24.0)
                        .radius(t.r_sm)
                        .fill(Color::srgb(preset.rgb))
                        .border(if on { 2.0 } else { 1.0 }, if on { t.text } else { t.border })
                        .cursor(Cursor::Pointer)
                        .help(preset.label)
                        .on_press(move |s: &mut AppState| s.set_accent_hex(hex)),
                );
            }

            let hex_row = row()
                .items_center()
                .gap(6.0)
                .child(
                    row()
                        .w(96.0)
                        .h(28.0)
                        .px(8.0)
                        .items_center()
                        .radius(t.r_sm)
                        .fill(t.surface)
                        .border(1.0, t.border)
                        .child(
                            text_input(&s.custom_accent_input, TextStyle::new(12.0, 500.0))
                                .key("settings-accent-hex")
                                .label("Custom accent hex color")
                                .placeholder("#FF8800", t.text_muted)
                                .color(t.text)
                                .w_full()
                                .on_edit(|s: &mut AppState| &mut s.custom_accent_input)
                                .on_submit(|s: &mut AppState, _| {
                                    let hex = s.custom_accent_input.text.clone();
                                    s.set_accent_hex(&hex);
                                }),
                        ),
                )
                .child(
                    seg_chip("Apply", false, t).on_press(|s: &mut AppState| {
                        let hex = s.custom_accent_input.text.clone();
                        s.set_accent_hex(&hex);
                    }),
                );

            let icon_picker = row()
                .gap(8.0)
                .items_center()
                .child(app_icon_card(
                    "icon-opt-auto",
                    "Auto",
                    s.settings.app_icon_style == AppIconStyle::Auto,
                    t.dark,
                    t,
                    AppIconStyle::Auto,
                ))
                .child(app_icon_card(
                    "icon-opt-dark",
                    "Dark",
                    s.settings.app_icon_style == AppIconStyle::Dark,
                    true,
                    t,
                    AppIconStyle::Dark,
                ))
                .child(app_icon_card(
                    "icon-opt-light",
                    "Light",
                    s.settings.app_icon_style == AppIconStyle::Light,
                    false,
                    t,
                    AppIconStyle::Light,
                ));

            let basic = col()
                .w_full()
                .gap(14.0)
                .child(group_title("Appearance", t))
                .child(setting_row(
                    "Theme Mode",
                    "Switch between matte dark charcoal, light mode, or follow macOS appearance.",
                    theme_row,
                    t,
                ))
                .child(setting_row(
                    "App Icon (Ansuz ᚨ)",
                    "Switch the live macOS Dock icon between Obsidian Dark and Alabaster Light Ansuz (ᚨ) icons.",
                    icon_picker,
                    t,
                ))
                .child(setting_row(
                    "Accent Color",
                    "Customize Ansuz's signature amber accent across controls, seek bar, and badges.",
                    col().items_end().gap(8.0).child(swatches).child(hex_row),
                    t,
                ))
                .child(group_title("Startup", t))
                .child(toggle_row(
                    "Open on Home Library",
                    "Show Continue Watching and media folders on startup instead of an empty player.",
                    s.settings.open_on_home,
                    t,
                    |s| {
                        s.settings.open_on_home = !s.settings.open_on_home;
                        s.persist_settings();
                    },
                ))
                .child(toggle_row(
                    "Remember Window Size",
                    "Restore your last window dimensions when relaunching Ansuz.",
                    s.settings.remember_window_size,
                    t,
                    |s| {
                        s.settings.remember_window_size = !s.settings.remember_window_size;
                        s.persist_settings();
                    },
                ));

            let adv = col().w_full().gap(10.0).child(setting_row(
                "Reset All Preferences",
                "Restore factory defaults for appearance, playback, and subtitle settings.",
                seg_chip("Reset Defaults", false, t).on_press(|s: &mut AppState, tx: &mut Tx| {
                    s.settings = Default::default();
                    s.global_subtitle_defaults =
                        crate::persistence::SubtitleAppearance::from_settings(&s.settings);
                    s.sub_scale = s.settings.subtitle_scale;
                    s.set_theme_mode(ThemeMode::Dark, tx);
                    s.sync_subtitle_style();
                    s.engine
                        .send(crate::vlc::EngineCommand::SetSubScale(s.sub_scale));
                    s.persist_settings();
                    s.show_osd("Settings Reset to Defaults", None);
                }),
                t,
            ));

            (basic, adv)
        }
        SettingsCategory::Interface => {
            let basic = col()
                .w_full()
                .gap(12.0)
                .child(group_title("Player Chrome", t))
                .child(toggle_row(
                    "Auto-Hide Top & Bottom Bars",
                    "Fade player chrome automatically during playback until you move the pointer.",
                    s.settings.auto_hide_controls,
                    t,
                    |s| {
                        s.settings.auto_hide_controls = !s.settings.auto_hide_controls;
                        s.persist_settings();
                    },
                ))
                .child(toggle_row(
                    "Show Top Bar in Fullscreen",
                    "Keep media title and folder breadcrumb accessible on hover in fullscreen.",
                    s.settings.show_top_bar_in_fullscreen,
                    t,
                    |s| {
                        s.settings.show_top_bar_in_fullscreen =
                            !s.settings.show_top_bar_in_fullscreen;
                        s.persist_settings();
                    },
                ))
                .child(toggle_row(
                    "Show Keyboard Shortcuts in OSD",
                    "Display the pressed hotkey badge next to on-screen feedback messages.",
                    s.settings.show_osd_shortcuts,
                    t,
                    |s| {
                        s.settings.show_osd_shortcuts = !s.settings.show_osd_shortcuts;
                        s.persist_settings();
                    },
                ));
            let adv = col().w_full().gap(10.0).child(setting_row(
                "Auto-Hide Delay",
                "Seconds of pointer stillness before player controls fade away.",
                choice_chips(
                    &[("1.5 s", 1.5f32), ("2.5 s", 2.5), ("4.0 s", 4.0)],
                    s.settings.auto_hide_delay_sec,
                    t,
                    |s, v| {
                        s.settings.auto_hide_delay_sec = v;
                        s.persist_settings();
                    },
                ),
                t,
            ));
            (basic, adv)
        }
        SettingsCategory::Privacy => {
            let basic = col()
                .w_full()
                .gap(12.0)
                .child(group_title("History & Telemetry", t))
                .child(toggle_row(
                    "Save Recent Media History",
                    "Track recently played videos and songs for the Home dashboard.",
                    s.settings.save_recent_history,
                    t,
                    |s| {
                        s.settings.save_recent_history = !s.settings.save_recent_history;
                        s.persist_settings();
                    },
                ))
                .child(toggle_row(
                    "Remember Resume Positions",
                    "Store playback timestamps locally so you can continue where you left off.",
                    s.settings.save_resume_positions,
                    t,
                    |s| {
                        s.settings.save_resume_positions = !s.settings.save_resume_positions;
                        s.persist_settings();
                    },
                ))
                .child(toggle_row(
                    "Allow Metadata Network Access",
                    "Permit libVLC to fetch remote cover art or stream metadata.",
                    s.settings.allow_metadata_network,
                    t,
                    |s| {
                        s.settings.allow_metadata_network = !s.settings.allow_metadata_network;
                        s.persist_settings();
                    },
                ));
            let adv = col().w_full().gap(10.0).child(setting_row(
                "Clear Local History",
                "Erase recent items and saved resume timestamps from disk.",
                seg_chip("Clear History", false, t).on_press(|s: &mut AppState| {
                    s.store.recent.clear();
                    s.store.resume_map.clear();
                    s.persist_library();
                    s.show_osd("Watch History Cleared", None);
                }),
                t,
            ));
            (basic, adv)
        }
        SettingsCategory::Controls => {
            let basic = col()
                .w_full()
                .gap(12.0)
                .child(group_title("Keyboard & Pointer", t))
                .child(setting_row(
                    "Short Seek Jump (← / →)",
                    "Number of seconds skipped on Left/Right arrow press.",
                    choice_chips_i32(&[("3 s", 3), ("5 s", 5), ("10 s", 10)], s.settings.short_jump_sec, t, |s, v| {
                        s.settings.short_jump_sec = v;
                        s.persist_settings();
                    }),
                    t,
                ))
                .child(setting_row(
                    "Long Seek Jump (Shift + ← / →)",
                    "Number of seconds skipped with Shift held.",
                    choice_chips_i32(&[("15 s", 15), ("30 s", 30), ("60 s", 60)], s.settings.long_jump_sec, t, |s, v| {
                        s.settings.long_jump_sec = v;
                        s.persist_settings();
                    }),
                    t,
                ))
                .child(toggle_row(
                    "Double-Click Video for Fullscreen",
                    "Toggle fullscreen when double-clicking the video canvas.",
                    s.settings.double_click_fullscreen,
                    t,
                    |s| {
                        s.settings.double_click_fullscreen = !s.settings.double_click_fullscreen;
                        s.persist_settings();
                    },
                ))
                .child(setting_row(
                    "Shortcut Reference",
                    "View all keyboard bindings in a dedicated dialog.",
                    seg_chip("Open Shortcuts (⌘/)", false, t).on_press(|s: &mut AppState| {
                        s.settings_open = false;
                        s.hotkeys_open = true;
                    }),
                    t,
                ));
            let adv = toggle_row(
                "Scroll Wheel Controls Volume",
                "Use trackpad/mouse scroll over the player to adjust volume.",
                s.settings.scroll_wheel_volume,
                t,
                |s| {
                    s.settings.scroll_wheel_volume = !s.settings.scroll_wheel_volume;
                    s.persist_settings();
                },
            );
            (basic, adv)
        }
        SettingsCategory::Playback => {
            let basic = col()
                .w_full()
                .gap(12.0)
                .child(group_title("Queue & Resume", t))
                .child(toggle_row(
                    "Auto-Queue Folder Episodes",
                    "Opening one episode automatically queues sibling videos in natural order.",
                    s.settings.auto_queue_folder_episodes,
                    t,
                    |s| {
                        s.settings.auto_queue_folder_episodes =
                            !s.settings.auto_queue_folder_episodes;
                        s.persist_settings();
                    },
                ))
                .child(toggle_row(
                    "Show Centered Resume Banner",
                    "Prompt to continue from saved timestamp right above the playback controls.",
                    s.settings.resume_prompt_enabled,
                    t,
                    |s| {
                        s.settings.resume_prompt_enabled = !s.settings.resume_prompt_enabled;
                        s.persist_settings();
                    },
                ))
                .child(setting_row(
                    "Default Playback Speed",
                    "Initial speed multiplier for newly opened files.",
                    choice_chips(
                        &[("0.75×", 0.75), ("1.0×", 1.0), ("1.25×", 1.25), ("1.5×", 1.5)],
                        s.settings.default_playback_speed,
                        t,
                        |s, v| {
                            s.settings.default_playback_speed = v;
                            s.persist_settings();
                        },
                    ),
                    t,
                ));
            let adv = toggle_row(
                "Pause When Minimized",
                "Automatically pause video playback when the window is minimized.",
                s.settings.pause_on_minimize,
                t,
                |s| {
                    s.settings.pause_on_minimize = !s.settings.pause_on_minimize;
                    s.persist_settings();
                },
            );
            (basic, adv)
        }
        SettingsCategory::Video => {
            let basic = col()
                .w_full()
                .gap(12.0)
                .child(group_title("Rendering & Decoding", t))
                .child(setting_row(
                    "Hardware-Accelerated Decoding",
                    "Use Apple VideoToolbox hardware decoders when supported by the codec.",
                    row().gap(4.0).children(
                        [
                            ("VideoToolbox", "Automatic (VideoToolbox)"),
                            ("Software", "Disabled (Software)"),
                        ]
                        .into_iter()
                        .map(|(lbl, val)| {
                            let on = s.settings.hardware_decoding == val;
                            seg_chip(lbl, on, t).on_press(move |s: &mut AppState| {
                                s.settings.hardware_decoding = val.into();
                                s.persist_settings();
                            })
                        }),
                    ),
                    t,
                ))
                .child(setting_row(
                    "Deinterlacing",
                    "Smooth interlaced broadcast video streams automatically.",
                    choice_chips_str(&["Auto", "On", "Off"], &s.settings.deinterlace, t, |s, v| {
                        s.settings.deinterlace = v.into();
                        s.persist_settings();
                    }),
                    t,
                ))
                .child(toggle_row(
                    "Drop Late Frames",
                    "Keep audio/video synchronized if the CPU falls behind on heavy streams.",
                    s.settings.drop_late_frames,
                    t,
                    |s| {
                        s.settings.drop_late_frames = !s.settings.drop_late_frames;
                        s.persist_settings();
                    },
                ));
            let adv = setting_row(
                "Default Video Fit",
                "Choose whether videos fit inside the window or crop to fill.",
                choice_chips_str(&["Fit", "Fill", "1:1 Original"], &s.settings.default_fit_mode, t, |s, v| {
                    s.settings.default_fit_mode = v.into();
                    s.persist_settings();
                }),
                t,
            );
            (basic, adv)
        }
        SettingsCategory::Audio => {
            let aout_chips = row().gap(4.0).children(
                [
                    ("AVSampleBuffer", "avsamplebuffer"),
                    ("AUHAL", "auhal"),
                    ("Auto", "any"),
                ]
                .into_iter()
                .map(|(lbl, val)| {
                    let on = s.settings.audio_output_module == val;
                    seg_chip(lbl, on, t).on_press(move |s: &mut AppState| {
                        s.settings.audio_output_module = val.into();
                        s.engine
                            .send(crate::vlc::EngineCommand::SetAudioOutputModule(val.into()));
                        s.persist_settings();
                        s.show_osd(format!("Audio Output: {lbl}"), None);
                    })
                }),
            );
            let basic = col()
                .w_full()
                .gap(12.0)
                .child(group_title("Output & Boost", t))
                .child(setting_row(
                    "Audio Output Module",
                    "AVSampleBuffer supports modern macOS Spatial Audio & AirPods; AUHAL uses classic CoreAudio HAL.",
                    aout_chips,
                    t,
                ))
                .child(toggle_row(
                    "Allow 200% Volume Boost",
                    "Enable software amplification past 100% on the volume meter.",
                    s.settings.allow_volume_boost_200,
                    t,
                    |s| {
                        s.settings.allow_volume_boost_200 = !s.settings.allow_volume_boost_200;
                        if !s.settings.allow_volume_boost_200 && s.volume > 100 {
                            s.set_volume(100, None);
                        }
                        s.persist_settings();
                    },
                ))
                .child(toggle_row(
                    "Pitch-Preserving Time Stretch",
                    "Keep voices natural when changing playback speed.",
                    s.settings.audio_time_stretch,
                    t,
                    |s| {
                        s.settings.audio_time_stretch = !s.settings.audio_time_stretch;
                        s.persist_settings();
                    },
                ));
            let adv = setting_row(
                "Startup Volume",
                "Default output level when opening Ansuz.",
                choice_chips_i32(&[("75%", 75), ("100%", 100), ("125%", 125)], s.settings.default_volume, t, |s, v| {
                    s.settings.default_volume = v;
                    s.persist_settings();
                }),
                t,
            );
            (basic, adv)
        }
        SettingsCategory::Subtitles => {
            // Plain-English subtitle auto-detect choices replacing VLC's cryptic 0–4 fuzziness numbers!
            let mut detect_col = col().gap(4.0).w(240.0);
            for &opt in SubtitleAutoDetect::ALL {
                let on = s.settings.subtitle_auto_detect == opt;
                detect_col = detect_col.child(
                    row()
                        .w_full()
                        .h(26.0)
                        .px(8.0)
                        .items_center()
                        .radius(t.r_sm)
                        .fill(if on { t.accent_soft } else { t.surface })
                        .border(1.0, if on { t.accent } else { t.border_subtle })
                        .hover(t.surface_hover)
                        .cursor(Cursor::Pointer)
                        .on_press(move |s: &mut AppState| {
                            s.settings.subtitle_auto_detect = opt;
                            s.persist_settings();
                        })
                        .child(
                            text(opt.label())
                                .font(TextStyle::new(11.5, if on { 600.0 } else { 400.0 }))
                                .color(if on { t.accent } else { t.text }),
                        ),
                );
            }

            let mut sub_swatches = row().gap(6.0).items_center();
            for preset in SUBTITLE_COLOR_PRESETS {
                let name = preset.name;
                let on = s.settings.subtitle_color.eq_ignore_ascii_case(name);
                sub_swatches = sub_swatches.child(
                    el().key(format!("sub-color-{}", name.to_ascii_lowercase()))
                        .role("button")
                        .label(format!("Subtitle color {name}"))
                        .focusable(true)
                        .size(22.0, 22.0)
                        .radius(t.r_sm)
                        .fill(Color::srgb(preset.rgb))
                        .border(if on { 2.0 } else { 1.0 }, if on { t.accent } else { t.border })
                        .cursor(Cursor::Pointer)
                        .help(name)
                        .on_press(move |s: &mut AppState| s.set_subtitle_color(name)),
                );
            }

            let basic = col()
                .w_full()
                .gap(12.0)
                .child(group_title("Subtitle Discovery & Style", t))
                .child(setting_row(
                    "Subtitle Auto-Detection Precision",
                    "Plain-English matching rule for sibling .srt/.ass files in the same folder.",
                    detect_col,
                    t,
                ))
                .child(setting_row(
                    "Default Subtitle Language",
                    "Automatically select tracks matching this language when available.",
                    choice_chips_str(
                        &["English", "Japanese", "Spanish", "Off"],
                        &s.settings.default_subtitle_lang,
                        t,
                        |s, v| {
                            s.settings.default_subtitle_lang = v.into();
                            s.persist_settings();
                        },
                    ),
                    t,
                ))
                .child(setting_row(
                    "Subtitle Size",
                    "Default subtitle text size scale applied when opening videos (also saved per video).",
                    row().gap(4.0).children(
                        [("75%", 0.75f32), ("100%", 1.0), ("135%", 1.35), ("175%", 1.75)]
                            .into_iter()
                            .map(|(lbl, sc)| {
                                let on = (s.sub_scale - sc).abs() < 0.06;
                                seg_chip(lbl, on, t).on_press(move |s: &mut AppState| {
                                    s.set_sub_scale(sc);
                                })
                            }),
                    ),
                    t,
                ))
                .child(setting_row(
                    "Subtitle Text Color",
                    "Text color passed to libVLC's freetype renderer (White, Silver, Yellow, Gold, Cyan, Lime, Amber, Gray, Black).",
                    col()
                        .items_end()
                        .gap(4.0)
                        .child(sub_swatches)
                        .child(
                            text(s.settings.subtitle_color.clone())
                                .font(TextStyle::new(11.0, 500.0))
                                .color(t.text_muted),
                        ),
                    t,
                ));
            let adv = col()
                .w_full()
                .gap(10.0)
                .child(setting_row(
                    "Text Outline Thickness",
                    "Border drawn behind subtitle text for readability over bright scenes.",
                    choice_chips_str(
                        &["None", "Thin", "Normal", "Thick"],
                        &s.settings.subtitle_outline_thickness,
                        t,
                        |s, v| s.set_subtitle_outline_thickness(v),
                    ),
                    t,
                ))
                .child(setting_row(
                    "Background Box Opacity",
                    "Optional translucent dark plate behind subtitle lines.",
                    choice_chips_i32(
                        &[("0%", 0), ("25%", 25), ("50%", 50), ("75%", 75), ("100%", 100)],
                        s.settings.subtitle_bg_opacity,
                        t,
                        |s, v| s.set_subtitle_bg_opacity(v),
                    ),
                    t,
                ))
                .child(toggle_row(
                    "Bold Subtitle Font",
                    "Render subtitles in bold weight.",
                    s.settings.subtitle_bold,
                    t,
                    |s| s.set_subtitle_bold(!s.settings.subtitle_bold),
                ));
            (basic, adv)
        }
        SettingsCategory::Library => {
            let mut folders_col = col().w_full().gap(6.0);
            for (i, dir) in s.store.folders.iter().enumerate() {
                let d_remove = dir.clone();
                let d_pin = dir.clone();
                let pinned = s.store.pinned_folders.contains(dir);
                folders_col = folders_col.child(
                    row()
                        .key(format!("set-folder-{i}"))
                        .w_full()
                        .px(10.0)
                        .py(6.0)
                        .gap(8.0)
                        .items_center()
                        .radius(t.r_sm)
                        .fill(t.surface)
                        .border(1.0, t.border_subtle)
                        .child(icon(&icons::FOLDER, 14.0).color(t.accent))
                        .child(
                            text(dir.display().to_string())
                                .grow(1.0)
                                .min_w(0.0)
                                .font(TextStyle::new(11.5, 400.0))
                                .color(t.text)
                                .truncate_middle(),
                        )
                        .child(seg_chip(if pinned { "Pinned" } else { "Pin" }, pinned, t).on_press(
                            move |s: &mut AppState| s.toggle_pin_folder(d_pin.clone()),
                        ))
                        .child(seg_chip("Remove", false, t).on_press(move |s: &mut AppState| {
                            s.store.folders.retain(|f| f != &d_remove);
                            s.store.pinned_folders.retain(|f| f != &d_remove);
                            s.persist_library();
                            s.trigger_library_scan();
                        })),
                );
            }

            let basic = col()
                .w_full()
                .gap(12.0)
                .child(group_title("Watched Folders", t))
                .child(folders_col)
                .child(
                    row().gap(8.0).child(
                        seg_chip("+ Add Media Folder…", true, t)
                            .on_press(|_: &mut AppState, tx: &mut Tx| open_folder_dialog(tx)),
                    ),
                );
            let adv = toggle_row(
                "Auto-Scan Folders on Startup",
                "Refresh your media library in the background whenever Ansuz launches.",
                s.settings.auto_scan_folders,
                t,
                |s| {
                    s.settings.auto_scan_folders = !s.settings.auto_scan_folders;
                    s.persist_settings();
                },
            );
            (basic, adv)
        }
        SettingsCategory::Network => {
            let basic = col()
                .w_full()
                .gap(12.0)
                .child(group_title("Streaming & Buffering", t))
                .child(setting_row(
                    "Network Cache Buffer",
                    "Milliseconds of pre-buffering for HTTP, HLS, and RTSP network streams.",
                    choice_chips_i32(
                        &[("300 ms", 300), ("1000 ms", 1000), ("3000 ms", 3000)],
                        s.settings.network_cache_ms,
                        t,
                        |s, v| {
                            s.settings.network_cache_ms = v;
                            s.persist_settings();
                        },
                    ),
                    t,
                ));
            let adv = toggle_row(
                "Prefer IPv4 Streams",
                "Force IPv4 resolution when dual-stack IPTV endpoints stall.",
                s.settings.prefer_ipv4,
                t,
                |s| {
                    s.settings.prefer_ipv4 = !s.settings.prefer_ipv4;
                    s.persist_settings();
                },
            );
            (basic, adv)
        }
        SettingsCategory::Performance => {
            let basic = col()
                .w_full()
                .gap(12.0)
                .child(group_title("Decoding", t))
                .child(setting_row(
                    "Skip H.264 Loop Filter",
                    "Trade slight visual smoothness for faster decoding on constrained hardware.",
                    choice_chips_str(
                        &["Never", "Non-ref", "All"],
                        &s.settings.skip_h264_loop_filter,
                        t,
                        |s, v| {
                            s.settings.skip_h264_loop_filter = v.into();
                            s.persist_settings();
                        },
                    ),
                    t,
                ))
                .child(setting_row(
                    "Decoding Threads",
                    "0 lets libVLC automatically match your Apple Silicon CPU cores.",
                    choice_chips_i32(&[("Auto (0)", 0), ("4", 4), ("8", 8)], s.settings.decoding_threads, t, |s, v| {
                        s.settings.decoding_threads = v;
                        s.persist_settings();
                    }),
                    t,
                ));
            let adv = toggle_row(
                "Real-Time Decoder Priority",
                "Prioritize media decoder threads during heavy system load.",
                s.settings.realtime_priority,
                t,
                |s| {
                    s.settings.realtime_priority = !s.settings.realtime_priority;
                    s.persist_settings();
                },
            );
            (basic, adv)
        }
        SettingsCategory::Extensions => {
            let basic = col()
                .w_full()
                .gap(12.0)
                .child(group_title("Bundled Media Engine", t))
                .child(setting_row(
                    "libVLC Version",
                    "Self-contained libVLC 4.0 runtime packaged inside Ansuz.",
                    text(&s.vlc_version)
                        .font(TextStyle::new(12.0, 600.0))
                        .color(t.accent),
                    t,
                ))
                .child(setting_row(
                    "Runtime Location",
                    "Active path from which libvlc.dylib and media plugins were loaded.",
                    text(if s.vlc_runtime_dir.is_empty() {
                        "Bundled (.app/Contents/Resources/vlc)".into()
                    } else {
                        s.vlc_runtime_dir.clone()
                    })
                    .font(TextStyle::new(11.0, 400.0))
                    .color(t.text_secondary)
                    .truncate_middle(),
                    t,
                ));
            let adv = text("Bundled libVLC 4.0 runtime plugins (396 modules) are managed automatically.")
                .font(TextStyle::new(11.5, 400.0))
                .color(t.text_muted)
                .wrap();
            (basic, adv)
        }
    };

    // Collapsible Advanced Options divider matching `13_settings_new_1100s.jpg`
    let adv_toggle = row()
        .key("settings-advanced-toggle")
        .role("button")
        .label("Toggle Advanced Options")
        .focusable(true)
        .w_full()
        .h(32.0)
        .center()
        .gap(6.0)
        .radius(t.r_sm)
        .fill(t.surface)
        .border(1.0, t.border_subtle)
        .hover(t.surface_hover)
        .cursor(Cursor::Pointer)
        .on_press(|s: &mut AppState| s.settings_advanced_open = !s.settings_advanced_open)
        .child(
            text("Advanced Options")
                .font(TextStyle::new(12.0, 500.0))
                .color(t.text_secondary),
        )
        .child(
            icon(
                if s.settings_advanced_open {
                    &icons::CHEVRON_DOWN
                } else {
                    &icons::CHEVRON_RIGHT
                },
                13.0,
            )
            .color(t.text_muted),
        );

    let mut out = col().w_full().gap(14.0).child(basic).child(adv_toggle);
    if s.settings_advanced_open {
        out = out.child(
            col()
                .w_full()
                .padding(12.0)
                .gap(10.0)
                .radius(t.r_md)
                .fill(t.surface)
                .border(1.0, t.border_subtle)
                .child(advanced),
        );
    }
    out
}

fn group_title(label: &str, t: &VlcTokens) -> El {
    text(label)
        .font(TextStyle::new(12.5, 600.0))
        .color(t.text)
        .pt(2.0)
}

fn setting_row(title: &str, info_tip: &'static str, control: El, t: &VlcTokens) -> El {
    row()
        .w_full()
        .py(4.0)
        .gap(12.0)
        .items_center()
        .justify_between()
        .child(
            row()
                .items_center()
                .gap(6.0)
                .min_w(0.0)
                .grow(1.0)
                .child(
                    text(title)
                        .font(TextStyle::new(12.5, 400.0))
                        .color(t.text),
                )
                .child(
                    el().size(16.0, 16.0)
                        .center()
                        .radius(8.0)
                        .help(info_tip)
                        .child(icon(&icons::INFO, 13.0).color(t.text_muted)),
                ),
        )
        .child(control)
}

fn toggle_row(
    title: &str,
    info_tip: &'static str,
    on: bool,
    t: &VlcTokens,
    on_toggle: impl Fn(&mut AppState) + 'static,
) -> El {
    let sw = el()
        .role("switch")
        .label(title)
        .checked(on)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .on_press(on_toggle)
        .child(rect_switch_visual(on, t));
    setting_row(title, info_tip, sw, t)
}

fn app_icon_card(
    key: &'static str,
    label: &'static str,
    active: bool,
    preview_dark: bool,
    t: &VlcTokens,
    style: AppIconStyle,
) -> El {
    col()
        .key(key)
        .role("button")
        .label(format!("{label} app icon"))
        .focusable(true)
        .w(66.0)
        .py(6.0)
        .px(6.0)
        .gap(4.0)
        .items_center()
        .radius(t.r_md)
        .fill(if active { t.accent_soft } else { t.surface })
        .border(1.0, if active { t.accent } else { t.border })
        .hover(t.surface_hover)
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut AppState| {
            s.set_app_icon_style(style);
            s.show_osd(format!("App Icon: {label}"), None);
        })
        .child(
            el().size(44.0, 44.0)
                .pixels(&macos_icon::preview_pixels(preview_dark)),
        )
        .child(
            text(label)
                .font(TextStyle::new(10.5, if active { 600.0 } else { 500.0 }))
                .color(if active { t.accent } else { t.text_secondary }),
        )
}

fn seg_chip(label: &str, active: bool, t: &VlcTokens) -> El {
    el().role("button")
        .label(label)
        .focusable(true)
        .h(26.0)
        .px(10.0)
        .center()
        .radius(t.r_sm)
        .fill(if active { t.accent_soft } else { t.surface })
        .border(1.0, if active { t.accent } else { t.border })
        .hover(t.surface_hover)
        .cursor(Cursor::Pointer)
        .child(
            text(label)
                .font(TextStyle::new(11.5, if active { 600.0 } else { 500.0 }))
                .color(if active { t.accent } else { t.text }),
        )
}

fn choice_chips(
    options: &[(&'static str, f32)],
    current: f32,
    t: &VlcTokens,
    on_pick: impl Fn(&mut AppState, f32) + Copy + 'static,
) -> El {
    let mut r = row().gap(4.0);
    for &(lbl, val) in options {
        let on = (current - val).abs() < 0.02;
        r = r.child(seg_chip(lbl, on, t).on_press(move |s: &mut AppState| on_pick(s, val)));
    }
    r
}

fn choice_chips_i32(
    options: &[(&'static str, i32)],
    current: i32,
    t: &VlcTokens,
    on_pick: impl Fn(&mut AppState, i32) + Copy + 'static,
) -> El {
    let mut r = row().gap(4.0);
    for &(lbl, val) in options {
        let on = current == val;
        r = r.child(seg_chip(lbl, on, t).on_press(move |s: &mut AppState| on_pick(s, val)));
    }
    r
}

fn choice_chips_str(
    options: &[&'static str],
    current: &str,
    t: &VlcTokens,
    on_pick: impl Fn(&mut AppState, &'static str) + Copy + 'static,
) -> El {
    let mut r = row().gap(4.0);
    for &lbl in options {
        let on = current == lbl;
        r = r.child(seg_chip(lbl, on, t).on_press(move |s: &mut AppState| on_pick(s, lbl)));
    }
    r
}
