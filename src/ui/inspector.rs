use std::time::{Duration, Instant};

use rune::{
    col, el, icon, row, text, Color, Cursor, El, GridTrack, Phase, ScrollSpec, TextStyle, Tx,
};

use crate::icons;
use crate::library::format_time_ms;
use crate::persistence::SUBTITLE_COLOR_PRESETS;
use crate::state::{
    AppState, InspectorTab, VideoFitMode, VideoFlip, EQ_BAND_LABELS, FRIENDLY_EQ_PRESETS,
};
use crate::theme::VlcTokens;
use crate::ui::player::open_subtitle_file_dialog;
use crate::vlc::EngineCommand;

pub fn inspector_sidebar(s: &AppState, active: InspectorTab, t: &VlcTokens) -> El {
    let mut tabs = row()
        .w_full()
        .h(40.0)
        .px(6.0)
        .items_center()
        .border_sides([0.0, 0.0, 1.0, 0.0], t.border_subtle);

    for &tab in InspectorTab::ALL {
        let is_on = tab == active;
        tabs = tabs.child(
            col()
                .key(format!("insp-tab-{}", tab.label()))
                .role("tab")
                .label(tab.label())
                .focusable(true)
                .grow(1.0)
                .h_full()
                .justify_between()
                .items_center()
                .pt(10.0)
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut AppState| {
                    s.inspector_tab = Some(tab);
                })
                .child(
                    text(tab.label())
                        .font(TextStyle::new(11.5, if is_on { 600.0 } else { 500.0 }))
                        .color(if is_on { t.text } else { t.text_muted }),
                )
                .child(
                    el().w_full()
                        .h(2.0)
                        .fill(if is_on { t.accent } else { Color::TRANSPARENT }),
                ),
        );
    }

    tabs = tabs.child(
        el().key("insp-close")
            .role("button")
            .label("Close inspector")
            .focusable(true)
            .size(24.0, 24.0)
            .center()
            .radius(t.r_sm)
            .hover(t.surface_hover)
            .cursor(Cursor::Pointer)
            .on_press(|s: &mut AppState| s.inspector_tab = None)
            .child(icon(&icons::CLOSE, 13.0).color(t.text_muted)),
    );

    let body = match active {
        InspectorTab::Subtitles => subtitles_tab(s, t),
        InspectorTab::Audio => audio_tab(s, t),
        InspectorTab::Video => video_tab(s, t),
        InspectorTab::Playback => playback_tab(s, t),
    };

    col()
        .key("player-inspector-sidebar")
        .w(324.0)
        .h_full()
        .fill(t.surface)
        .border_sides([0.0, 0.0, 0.0, 1.0], t.border)
        .child(tabs)
        .child(
            col()
                .key("insp-scroll")
                .grow(1.0)
                .min_h(0.0)
                .w_full()
                .scroll(ScrollSpec::default())
                .padding(14.0)
                .gap(14.0)
                .child(body),
        )
}

fn subtitles_tab(s: &AppState, t: &VlcTokens) -> El {
    let sub_rows = s.subtitle_tracks.len() + 1;
    let list_h = ((sub_rows as f32) * 32.0).min(210.0);
    let mut track_list = col()
        .key("insp-sub-tracks-scroll")
        .w_full()
        .h(list_h)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .gap(4.0);
    let none_on = !s.subtitle_tracks.iter().any(|st| st.selected);
    track_list = track_list.child(
        pill_row("Off (No Subtitles)", none_on, t).on_press(|s: &mut AppState| {
            s.select_subtitle_track(None);
        }),
    );
    for tr in &s.subtitle_tracks {
        let id = tr.id.clone();
        track_list = track_list.child(pill_row(&tr.name, tr.selected, t).on_press(
            move |s: &mut AppState| {
                s.select_subtitle_track(Some(id.clone()));
            },
        ));
    }

    let add_sub_btn = row()
        .key("insp-add-sub")
        .role("button")
        .label("Load subtitle file")
        .focusable(true)
        .w_full()
        .h(30.0)
        .center()
        .gap(6.0)
        .radius(t.r_sm)
        .fill(t.surface_elevated)
        .border(1.0, t.border)
        .hover(t.surface_hover)
        .cursor(Cursor::Pointer)
        .on_press(|_: &mut AppState, tx: &mut Tx| open_subtitle_file_dialog(tx))
        .child(icon(&icons::PLUS, 13.0).color(t.accent))
        .child(
            text("Add Subtitle File…")
                .font(TextStyle::new(12.0, 500.0))
                .color(t.text),
        );

    let delay_norm = ((s.sub_delay_ms as f32 + 10_000.0) / 20_000.0).clamp(0.0, 1.0);
    let delay_slider = param_slider(
        "insp-sub-delay",
        "Subtitle Track Delay",
        &format!("{:+.2} s", s.sub_delay_ms as f32 / 1000.0),
        delay_norm,
        "-10 s",
        "0 s",
        "+10 s",
        t,
        |s, f| {
            let ms = ((f * 20_000.0 - 10_000.0) / 50.0).round() as i64 * 50;
            s.set_sub_delay_ms(ms, None);
        },
    );

    let scale_norm = ((s.sub_scale - 0.5) / 2.0).clamp(0.0, 1.0);
    let scale_slider = param_slider(
        "insp-sub-scale",
        "Subtitle Size",
        &format!("{}%", (s.sub_scale * 100.0).round() as i32),
        scale_norm,
        "50%",
        "100%",
        "250%",
        t,
        |s, f| {
            let sc = ((0.5 + f * 2.0) * 20.0).round() / 20.0;
            s.set_sub_scale(sc);
        },
    );

    let size_presets = row()
        .w_full()
        .gap(4.0)
        .children([("Small", 0.75f32), ("Medium", 1.0), ("Large", 1.35), ("XL", 1.75)].into_iter().map(
            |(lbl, val)| {
                let on = (s.sub_scale - val).abs() < 0.06;
                chip_btn(lbl, on, t).on_press(move |s: &mut AppState| s.set_sub_scale(val))
            },
        ));

    let mut sub_color_row = row().w_full().gap(5.0).items_center();
    for preset in SUBTITLE_COLOR_PRESETS {
        let name = preset.name;
        let on = s.settings.subtitle_color.eq_ignore_ascii_case(name);
        sub_color_row = sub_color_row.child(
            el().key(format!("insp-sub-color-{}", name.to_ascii_lowercase()))
                .role("button")
                .label(format!("Subtitle color {name}"))
                .focusable(true)
                .size(20.0, 20.0)
                .radius(t.r_sm)
                .fill(Color::srgb(preset.rgb))
                .border(if on { 2.0 } else { 1.0 }, if on { t.accent } else { t.border })
                .cursor(Cursor::Pointer)
                .help(name)
                .on_press(move |s: &mut AppState| s.set_subtitle_color(name)),
        );
    }

    let outline_pills = row().w_full().gap(4.0).children(
        ["None", "Thin", "Normal", "Thick"].into_iter().map(|th| {
            let on = s.settings.subtitle_outline_thickness == th;
            chip_btn(th, on, t).on_press(move |s: &mut AppState| {
                s.set_subtitle_outline_thickness(th);
            })
        }),
    );

    let bg_pills = row().w_full().gap(4.0).children(
        [("0%", 0), ("25%", 25), ("50%", 50), ("75%", 75), ("100%", 100)]
            .into_iter()
            .map(|(lbl, pct)| {
                let on = s.settings.subtitle_bg_opacity == pct;
                chip_btn(lbl, on, t).on_press(move |s: &mut AppState| {
                    s.set_subtitle_bg_opacity(pct);
                })
            }),
    );

    let bold_toggle = inline_switch("Bold Subtitle Text", s.settings.subtitle_bold, t).on_press(
        |s: &mut AppState| s.set_subtitle_bold(!s.settings.subtitle_bold),
    );

    let lang_pills = row().w_full().gap(4.0).children(
        ["English", "Japanese", "Spanish", "Off"]
            .into_iter()
            .map(|lang| {
                let on = s.settings.default_subtitle_lang == lang;
                chip_btn(lang, on, t).on_press(move |s: &mut AppState| {
                    s.settings.default_subtitle_lang = lang.into();
                    s.persist_settings();
                })
            }),
    );

    col()
        .w_full()
        .gap(14.0)
        .child(section_card(
            &format!("Tracks ({})", s.subtitle_tracks.len()),
            col().w_full().gap(8.0).child(track_list).child(add_sub_btn),
            t,
        ))
        .child(section_card(
            "Synchronization",
            col()
                .w_full()
                .gap(10.0)
                .child(delay_slider)
                .child(
                    row()
                        .w_full()
                        .gap(4.0)
                        .child(
                            chip_btn("-100 ms", false, t)
                                .on_press(|s: &mut AppState| s.set_sub_delay_ms(s.sub_delay_ms - 100, Some("G"))),
                        )
                        .child(
                            chip_btn("Reset", s.sub_delay_ms == 0, t)
                                .on_press(|s: &mut AppState| s.set_sub_delay_ms(0, None)),
                        )
                        .child(
                            chip_btn("+100 ms", false, t)
                                .on_press(|s: &mut AppState| s.set_sub_delay_ms(s.sub_delay_ms + 100, Some("H"))),
                        ),
                ),
            t,
        ))
        .child(section_card(
            "Appearance & Default",
            col()
                .w_full()
                .gap(10.0)
                .child(scale_slider)
                .child(size_presets)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(
                            text("Color")
                                .font(TextStyle::new(11.5, 500.0))
                                .color(t.text_secondary),
                        )
                        .child(
                            text(s.settings.subtitle_color.clone())
                                .font(TextStyle::new(11.0, 500.0))
                                .color(t.text_muted),
                        ),
                )
                .child(sub_color_row)
                .child(
                    text("Outline")
                        .font(TextStyle::new(11.5, 500.0))
                        .color(t.text_secondary),
                )
                .child(outline_pills)
                .child(
                    text("Background Opacity")
                        .font(TextStyle::new(11.5, 500.0))
                        .color(t.text_secondary),
                )
                .child(bg_pills)
                .child(bold_toggle)
                .child(
                    text("Preferred Language")
                        .font(TextStyle::new(11.5, 500.0))
                        .color(t.text_secondary),
                )
                .child(lang_pills),
            t,
        ))
}

fn audio_tab(s: &AppState, t: &VlcTokens) -> El {
    let track_rows = s.audio_tracks.len().max(1);
    let track_h = ((track_rows as f32) * 32.0).min(180.0);
    let mut track_list = col()
        .key("insp-audio-tracks-scroll")
        .w_full()
        .h(track_h)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .gap(4.0);
    if s.audio_tracks.is_empty() {
        track_list = track_list.child(
            text("No audio tracks detected")
                .font(TextStyle::new(12.0, 400.0))
                .color(t.text_muted),
        );
    } else {
        for tr in &s.audio_tracks {
            let id = tr.id.clone();
            track_list = track_list.child(pill_row(&tr.name, tr.selected, t).on_press(
                move |s: &mut AppState| {
                    s.select_audio_track(Some(id.clone()));
                },
            ));
        }
    }

    let dev_rows = s.audio_devices.len().max(1);
    let dev_h = ((dev_rows as f32) * 32.0).min(150.0);
    let mut device_list = col()
        .key("insp-audio-devices-scroll")
        .w_full()
        .h(dev_h)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .gap(4.0);
    if s.audio_devices.is_empty() {
        device_list = device_list.child(
            text("System Default Output")
                .font(TextStyle::new(12.0, 400.0))
                .color(t.text_secondary),
        );
    } else {
        for dev in &s.audio_devices {
            let id = dev.id.clone();
            let active = s.active_audio_device.as_deref() == Some(dev.id.as_str());
            device_list = device_list.child(pill_row(&dev.description, active, t).on_press(
                move |s: &mut AppState| {
                    s.select_audio_device(id.clone());
                },
            ));
        }
    }

    let delay_norm = ((s.audio_delay_ms as f32 + 5_000.0) / 10_000.0).clamp(0.0, 1.0);
    let delay_slider = param_slider(
        "insp-audio-delay",
        "Audio Sync Delay",
        &format!("{:+.2} s", s.audio_delay_ms as f32 / 1000.0),
        delay_norm,
        "-5 s",
        "0 s",
        "+5 s",
        t,
        |s, f| {
            let ms = ((f * 10_000.0 - 5_000.0) / 50.0).round() as i64 * 50;
            s.set_audio_delay_ms(ms, None);
        },
    );

    // Friendly EQ presets (2 rows of 3)
    let preset_row_1 = row().w_full().gap(4.0).children(
        FRIENDLY_EQ_PRESETS[0..3].iter().map(|p| {
            let name = p.name;
            let on = s.eq_preset == name;
            chip_btn(name, on, t).on_press(move |s: &mut AppState| s.apply_eq_preset(name))
        }),
    );
    let preset_row_2 = row().w_full().gap(4.0).children(
        FRIENDLY_EQ_PRESETS[3..6].iter().map(|p| {
            let name = p.name;
            let on = s.eq_preset == name;
            chip_btn(name, on, t).on_press(move |s: &mut AppState| s.apply_eq_preset(name))
        }),
    );

    let eq_toggle = inline_switch("Enable Equalizer", s.eq_enabled, t).on_press(|s: &mut AppState| {
        s.eq_enabled = !s.eq_enabled;
        s.sync_equalizer();
    });

    let preamp_norm = ((s.eq_preamp + 20.0) / 40.0).clamp(0.0, 1.0);
    let preamp_slider = param_slider(
        "insp-eq-preamp",
        "Preamp",
        &format!("{:+.1} dB", s.eq_preamp),
        preamp_norm,
        "-20",
        "0",
        "+20",
        t,
        |s, f| {
            s.eq_preamp = ((f * 40.0 - 20.0) * 2.0).round() / 2.0;
            s.eq_enabled = true;
            s.eq_preset = "Custom".into();
            s.sync_equalizer();
        },
    );

    // 10-band interactive bar EQ
    let mut eq_bars = row().w_full().h(88.0).gap(4.0).items_end().pt(4.0);
    for idx in 0..10 {
        let amp = s.eq_bands[idx];
        let norm = ((amp + 20.0) / 40.0).clamp(0.0, 1.0);
        let fill_h = (norm * 58.0).max(4.0);
        eq_bars = eq_bars.child(
            col()
                .key(format!("eq-band-{idx}"))
                .grow(1.0)
                .h_full()
                .items_center()
                .justify_end()
                .gap(4.0)
                .cursor(Cursor::Pointer)
                .on_drag(move |s: &mut AppState, drag, _| {
                    let y_frac = 1.0 - (drag.y / drag.h.max(1.0)).clamp(0.0, 1.0);
                    s.eq_bands[idx] = ((y_frac * 40.0 - 20.0) * 2.0).round() / 2.0;
                    s.eq_enabled = true;
                    s.eq_preset = "Custom".into();
                    s.sync_equalizer();
                })
                .child(
                    el().w(14.0)
                        .h(62.0)
                        .radius(3.0)
                        .fill(t.surface_elevated)
                        .border(1.0, t.border_subtle)
                        .child(
                            col()
                                .w_full()
                                .h_full()
                                .justify_end()
                                .padding(2.0)
                                .child(
                                    el().w_full()
                                        .h(fill_h)
                                        .radius(2.0)
                                        .fill(if s.eq_enabled {
                                            t.accent
                                        } else {
                                            t.text_muted
                                        }),
                                ),
                        ),
                )
                .child(
                    text(EQ_BAND_LABELS[idx])
                        .font(TextStyle::new(9.0, 500.0))
                        .color(t.text_muted),
                ),
        );
    }

    col()
        .w_full()
        .gap(14.0)
        .child(section_card(
            &format!("Audio Tracks ({})", s.audio_tracks.len()),
            track_list,
            t,
        ))
        .child(section_card(
            &format!("Output Device ({})", s.audio_devices.len().max(1)),
            device_list,
            t,
        ))
        .child(section_card("Synchronization", delay_slider, t))
        .child(section_card(
            "Equalizer",
            col()
                .w_full()
                .gap(8.0)
                .child(eq_toggle)
                .child(preset_row_1)
                .child(preset_row_2)
                .child(preamp_slider)
                .child(eq_bars),
            t,
        ))
}

fn video_tab(s: &AppState, t: &VlcTokens) -> El {
    // Flip segmented control matching Juxtopposed video screenshot (04_video_filters_542s.jpg)
    let flip_row = row().w_full().gap(4.0).children(
        [
            ("None", VideoFlip::None),
            ("Horizontal", VideoFlip::Horizontal),
            ("Vertical", VideoFlip::Vertical),
        ]
        .into_iter()
        .map(|(lbl, mode)| {
            let on = s.video_flip == mode;
            chip_btn(lbl, on, t).on_press(move |s: &mut AppState| {
                s.set_video_flip(mode);
            })
        }),
    );

    let rot_row = row().w_full().gap(4.0).children(
        [0, 90, 180, 270].into_iter().map(|deg| {
            let on = s.video_rotate_deg == deg;
            chip_btn(&format!("{deg}°"), on, t).on_press(move |s: &mut AppState| {
                s.set_video_rotate_deg(deg);
            })
        }),
    );

    let fit_row = row().w_full().gap(4.0).children(
        [VideoFitMode::Fit, VideoFitMode::Fill, VideoFitMode::Original]
            .into_iter()
            .map(|mode| {
                let on = s.video_fit == mode;
                chip_btn(mode.label(), on, t).on_press(move |s: &mut AppState| {
                    s.set_video_fit(mode);
                })
            }),
    );

    let aspect_row = row().w_full().gap(4.0).children(
        ["Default", "16:9", "21:9", "4:3", "1:1"]
            .into_iter()
            .map(|ar| {
                let on = s.aspect_ratio == ar;
                chip_btn(ar, on, t).on_press(move |s: &mut AppState| s.set_aspect_ratio(ar))
            }),
    );

    let crop_row = row().w_full().gap(4.0).children(
        ["Default", "16:9", "21:9", "4:3", "1:1"]
            .into_iter()
            .map(|cr| {
                let on = s.crop_ratio == cr;
                chip_btn(cr, on, t).on_press(move |s: &mut AppState| s.set_crop_ratio(cr))
            }),
    );

    let adj_toggle = inline_switch("Color Adjustments", s.video_adjust.enabled, t).on_press(
        |s: &mut AppState| {
            s.video_adjust.enabled = !s.video_adjust.enabled;
            s.save_video_adjust();
        },
    );

    let adj = &s.video_adjust;
    let bright_s = param_slider(
        "insp-vid-bright",
        "Brightness",
        &format!("{:.2}", adj.brightness),
        (adj.brightness / 2.0).clamp(0.0, 1.0),
        "0",
        "1.0",
        "2.0",
        t,
        |s, f| {
            s.video_adjust.enabled = true;
            s.video_adjust.brightness = (f * 2.0).clamp(0.0, 2.0);
            s.save_video_adjust();
        },
    );
    let contrast_s = param_slider(
        "insp-vid-contrast",
        "Contrast",
        &format!("{:.2}", adj.contrast),
        (adj.contrast / 2.0).clamp(0.0, 1.0),
        "0",
        "1.0",
        "2.0",
        t,
        |s, f| {
            s.video_adjust.enabled = true;
            s.video_adjust.contrast = (f * 2.0).clamp(0.0, 2.0);
            s.save_video_adjust();
        },
    );
    let sat_s = param_slider(
        "insp-vid-sat",
        "Saturation",
        &format!("{:.2}", adj.saturation),
        (adj.saturation / 3.0).clamp(0.0, 1.0),
        "0",
        "1.0",
        "3.0",
        t,
        |s, f| {
            s.video_adjust.enabled = true;
            s.video_adjust.saturation = (f * 3.0).clamp(0.0, 3.0);
            s.save_video_adjust();
        },
    );
    let gamma_s = param_slider(
        "insp-vid-gamma",
        "Gamma",
        &format!("{:.2}", adj.gamma),
        ((adj.gamma - 0.1) / 3.9).clamp(0.0, 1.0),
        "0.1",
        "1.0",
        "4.0",
        t,
        |s, f| {
            s.video_adjust.enabled = true;
            s.video_adjust.gamma = (0.1 + f * 3.9).clamp(0.1, 4.0);
            s.save_video_adjust();
        },
    );

    let reset_btn = chip_btn("Reset Video Adjustments", false, t).on_press(|s: &mut AppState| {
        s.reset_video_transforms();
    });

    col()
        .w_full()
        .gap(14.0)
        .child(section_card(
            "Transform & Framing",
            col()
                .w_full()
                .gap(8.0)
                .child(sub_label("Flip", t))
                .child(flip_row)
                .child(sub_label("Rotate", t))
                .child(rot_row)
                .child(sub_label("Zoom / Fit", t))
                .child(fit_row)
                .child(sub_label("Aspect Ratio", t))
                .child(aspect_row)
                .child(sub_label("Crop", t))
                .child(crop_row),
            t,
        ))
        .child(section_card(
            "Picture Filters",
            col()
                .w_full()
                .gap(10.0)
                .child(adj_toggle)
                .child(bright_s)
                .child(contrast_s)
                .child(sat_s)
                .child(gamma_s)
                .child(reset_btn),
            t,
        ))
}

fn playback_tab(s: &AppState, t: &VlcTokens) -> El {
    let rate_norm = ((s.rate - 0.25) / 3.75).clamp(0.0, 1.0);
    let speed_slider = param_slider(
        "insp-speed",
        "Playback Speed",
        &format!("{:.2}×", s.rate),
        rate_norm,
        "0.25×",
        "1.0×",
        "4.0×",
        t,
        |s, f| {
            let r = 0.25 + f * 3.75;
            s.set_rate(r, None);
        },
    );

    let speed_chips = row().w_full().gap(4.0).children(
        [0.5f32, 0.75, 1.0, 1.25, 1.5, 2.0].into_iter().map(|r| {
            let on = (s.rate - r).abs() < 0.03;
            chip_btn(&format!("{r}×"), on, t).on_press(move |s: &mut AppState| s.set_rate(r, None))
        }),
    );

    let ab_row = row()
        .w_full()
        .gap(4.0)
        .child(
            chip_btn(
                &match s.ab_loop_a {
                    Some(ms) => format!("A: {}", format_time_ms(ms)),
                    None => "Set A".into(),
                },
                s.ab_loop_a.is_some(),
                t,
            )
            .on_press(|s: &mut AppState| {
                s.ab_loop_a = Some(s.time_ms);
                if let (Some(a), Some(b)) = (s.ab_loop_a, s.ab_loop_b) {
                    if b > a {
                        s.engine.send(EngineCommand::SetAbLoop(Some((a, b))));
                    }
                }
            }),
        )
        .child(
            chip_btn(
                &match s.ab_loop_b {
                    Some(ms) => format!("B: {}", format_time_ms(ms)),
                    None => "Set B".into(),
                },
                s.ab_loop_b.is_some(),
                t,
            )
            .on_press(|s: &mut AppState| {
                s.ab_loop_b = Some(s.time_ms);
                if let (Some(a), Some(b)) = (s.ab_loop_a, s.ab_loop_b) {
                    if b > a {
                        s.engine.send(EngineCommand::SetAbLoop(Some((a, b))));
                    }
                }
            }),
        )
        .child(chip_btn("Clear", false, t).on_press(|s: &mut AppState| {
            s.ab_loop_a = None;
            s.ab_loop_b = None;
            s.engine.send(EngineCommand::SetAbLoop(None));
        }));

    let frame_row = row()
        .w_full()
        .gap(6.0)
        .child(chip_btn("Prev Frame", false, t).on_press(|s: &mut AppState| {
            s.engine.send(EngineCommand::PrevFrame);
            s.show_osd("Previous Frame", None);
        }))
        .child(chip_btn("Next Frame [E]", false, t).on_press(|s: &mut AppState| {
            s.engine.send(EngineCommand::NextFrame);
            s.show_osd("Next Frame", Some("E"));
        }));

    let sleep_row = row().w_full().gap(4.0).children(
        [(None, "Off"), (Some(15), "15m"), (Some(30), "30m"), (Some(60), "60m")]
            .into_iter()
            .map(|(mins, lbl)| {
                let on = s.sleep_timer_mins == mins;
                chip_btn(lbl, on, t).on_press(move |s: &mut AppState| {
                    s.sleep_timer_mins = mins;
                    s.sleep_timer_end =
                        mins.map(|m| Instant::now() + Duration::from_secs(m as u64 * 60));
                    s.show_osd(
                        match mins {
                            Some(m) => format!("Sleep Timer: {m} min"),
                            None => "Sleep Timer Off".into(),
                        },
                        None,
                    );
                })
            }),
    );

    let osd_toggle = inline_switch("Show Shortcut Badges on OSD", s.settings.show_osd_shortcuts, t)
        .on_press(|s: &mut AppState| {
            s.settings.show_osd_shortcuts = !s.settings.show_osd_shortcuts;
            s.persist_settings();
        });

    let meta_rows = col()
        .w_full()
        .gap(5.0)
        .child(meta_kv(
            "Resolution",
            if s.media_meta.resolution.is_empty() {
                format!("{}×{}", s.video_width, s.video_height)
            } else {
                s.media_meta.resolution.clone()
            },
            t,
        ))
        .child(meta_kv(
            "Video Codec",
            if s.media_meta.video_codec.is_empty() {
                "—".into()
            } else {
                s.media_meta.video_codec.clone()
            },
            t,
        ))
        .child(meta_kv(
            "Audio Codec",
            if s.media_meta.audio_codec.is_empty() {
                "—".into()
            } else {
                s.media_meta.audio_codec.clone()
            },
            t,
        ))
        .child(meta_kv(
            "Audio Format",
            if s.media_meta.sample_rate.is_empty() {
                "—".into()
            } else {
                s.media_meta.sample_rate.clone()
            },
            t,
        ))
        .child(meta_kv("Backend", format!("libVLC {}", s.vlc_version), t));

    col()
        .w_full()
        .gap(14.0)
        .child(section_card(
            "Speed",
            col().w_full().gap(8.0).child(speed_slider).child(speed_chips),
            t,
        ))
        .child(section_card(
            "Loop & Frame Step",
            col()
                .w_full()
                .gap(8.0)
                .child(sub_label("A–B Loop", t))
                .child(ab_row)
                .child(sub_label("Frame Stepping", t))
                .child(frame_row),
            t,
        ))
        .child(section_card(
            "Extras",
            col()
                .w_full()
                .gap(10.0)
                .child(sub_label("Sleep Timer", t))
                .child(sleep_row)
                .child(osd_toggle),
            t,
        ))
        .child(section_card("Media Metadata", meta_rows, t))
}

fn section_card(title: &str, content: El, t: &VlcTokens) -> El {
    col()
        .w_full()
        .padding(10.0)
        .gap(8.0)
        .radius(t.r_md)
        .fill(t.canvas)
        .border(1.0, t.border_subtle)
        .child(
            text(title)
                .font(TextStyle::new(11.5, 600.0))
                .color(t.text_secondary),
        )
        .child(content)
}

fn sub_label(s: &str, t: &VlcTokens) -> El {
    text(s)
        .font(TextStyle::new(11.0, 500.0))
        .color(t.text_muted)
}

fn meta_kv(k: &str, v: String, t: &VlcTokens) -> El {
    row()
        .w_full()
        .justify_between()
        .items_center()
        .child(
            text(k)
                .font(TextStyle::new(11.5, 400.0))
                .color(t.text_muted),
        )
        .child(
            text(v)
                .font(TextStyle::new(11.5, 500.0))
                .color(t.text)
                .truncate(),
        )
}

fn pill_row(label: &str, active: bool, t: &VlcTokens) -> El {
    row()
        .w_full()
        .h(28.0)
        .px(8.0)
        .gap(8.0)
        .items_center()
        .radius(t.r_sm)
        .fill(if active {
            t.accent_soft
        } else {
            t.surface_elevated
        })
        .border(1.0, if active { t.accent } else { t.border_subtle })
        .hover(t.surface_hover)
        .cursor(Cursor::Pointer)
        .child(
            el().size(6.0, 6.0)
                .radius(3.0)
                .fill(if active { t.accent } else { t.text_muted }),
        )
        .child(
            text(label)
                .font(TextStyle::new(12.0, if active { 600.0 } else { 400.0 }))
                .color(if active { t.accent } else { t.text })
                .truncate(),
        )
}

fn chip_btn(label: &str, active: bool, t: &VlcTokens) -> El {
    el().role("button")
        .label(label)
        .focusable(true)
        .grow(1.0)
        .h(26.0)
        .px(6.0)
        .center()
        .radius(t.r_sm)
        .fill(if active {
            t.accent_soft
        } else {
            t.surface_elevated
        })
        .border(1.0, if active { t.accent } else { t.border_subtle })
        .hover(t.surface_hover)
        .cursor(Cursor::Pointer)
        .child(
            text(label)
                .font(TextStyle::new(11.0, if active { 600.0 } else { 500.0 }))
                .color(if active { t.accent } else { t.text_secondary }),
        )
}

fn inline_switch(label: &str, on: bool, t: &VlcTokens) -> El {
    row()
        .role("switch")
        .label(label)
        .checked(on)
        .focusable(true)
        .w_full()
        .h(28.0)
        .justify_between()
        .items_center()
        .cursor(Cursor::Pointer)
        .child(
            text(label)
                .font(TextStyle::new(12.0, 500.0))
                .color(t.text),
        )
        .child(rect_switch_visual(on, t))
}

/// Rectangular ON/OFF switch matching Juxtopposed's design (`13_settings_new_1100s.jpg`).
pub fn rect_switch_visual(on: bool, t: &VlcTokens) -> El {
    row()
        .w(44.0)
        .h(22.0)
        .padding(2.0)
        .radius(4.0)
        .fill(if on { t.accent_soft } else { t.surface_elevated })
        .border(1.0, if on { t.accent } else { t.border })
        .items_center()
        .justify_between()
        .child(if on {
            text("ON")
                .font(TextStyle::new(9.0, 700.0))
                .color(t.accent)
                .pl(3.0)
        } else {
            el().size(16.0, 16.0).radius(2.5).fill(t.text_muted)
        })
        .child(if on {
            el().size(16.0, 16.0).radius(2.5).fill(t.accent)
        } else {
            text("OFF")
                .font(TextStyle::new(8.5, 600.0))
                .color(t.text_muted)
                .pr(2.0)
        })
}

#[allow(clippy::too_many_arguments)]
fn param_slider(
    key: &'static str,
    label: &str,
    value_str: &str,
    frac: f32,
    min_lbl: &str,
    mid_lbl: &str,
    max_lbl: &str,
    t: &VlcTokens,
    on_change: impl Fn(&mut AppState, f32) + 'static,
) -> El {
    let frac = frac.clamp(0.0, 1.0);
    let knob_w = 8.0;
    let lead = (frac * 2.0).max(0.0001);
    let trail = ((1.0 - frac).max(0.0) * 2.0).max(0.0001);

    let track = el()
        .key(key)
        .role("slider")
        .label(label)
        .focusable(true)
        .w_full()
        .h(22.0)
        .cursor(Cursor::Pointer)
        .grid_columns(&[
            GridTrack::new(0.0, lead),
            GridTrack::fixed(knob_w),
            GridTrack::new(0.0, trail),
        ])
        .on_drag(move |s: &mut AppState, drag, _| {
            if matches!(drag.phase, Phase::Down | Phase::Move | Phase::Up) {
                let f = (drag.x / drag.w.max(1.0)).clamp(0.0, 1.0);
                on_change(s, f);
            }
        })
        .child(
            el().grid_place(0, 3, 0, 1)
                .h(6.0)
                .mt(8.0)
                .radius(3.0)
                .fill(t.surface_elevated)
                .border(1.0, t.border_subtle),
        )
        .child(
            el().grid_place(0, 1, 0, 1)
                .h(6.0)
                .mt(8.0)
                .radius(3.0)
                .fill(t.accent_soft),
        )
        .child(
            el().grid_place(1, 1, 0, 1)
                .w(knob_w)
                .h(14.0)
                .mt(4.0)
                .radius(2.5)
                .fill(t.accent),
        );

    col()
        .w_full()
        .gap(4.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    text(label)
                        .font(TextStyle::new(11.5, 500.0))
                        .color(t.text_secondary),
                )
                .child(
                    el().px(6.0)
                        .py(2.0)
                        .radius(3.0)
                        .fill(t.surface_elevated)
                        .border(1.0, t.border_subtle)
                        .child(
                            text(value_str)
                                .font(TextStyle::new(11.0, 600.0))
                                .color(t.text),
                        ),
                ),
        )
        .child(track)
        .child(
            row()
                .w_full()
                .justify_between()
                .child(
                    text(min_lbl)
                        .font(TextStyle::new(10.0, 400.0))
                        .color(t.text_muted),
                )
                .child(
                    text(mid_lbl)
                        .font(TextStyle::new(10.0, 400.0))
                        .color(t.text_muted),
                )
                .child(
                    text(max_lbl)
                        .font(TextStyle::new(10.0, 400.0))
                        .color(t.text_muted),
                ),
        )
}
