use rune::{
    col, el, icon, row, text, Color, Cursor, Cx, El, FileDialogOptions, ScrollSpec, TextStyle, Tx,
    WheelEvent,
};

use crate::icons;
use crate::library::format_time_ms;
use crate::state::{AppState, QuickPopover, VideoFlip, ViewMode};
use crate::theme::VlcTokens;
use crate::ui::controls::bottom_controls;
use crate::ui::inspector::inspector_sidebar;
use crate::ui::library_sidebar::compact_library_sidebar;
use crate::ui::queue::queue_drawer;
use crate::ui::top_bar::top_bar;

pub fn player_view(s: &AppState, cx: &Cx<AppState>, t: &VlcTokens, layer: &mut Vec<El>) -> El {
    let chrome_visible = s.should_show_chrome();
    let hide_cursor = s.should_hide_cursor();
    let has_sidebars = s.compact_library_open || s.queue_open || s.inspector_tab.is_some();
    let overlay_chrome = !has_sidebars && !s.current_is_audio && !s.pip_open;

    // Central video / audio canvas
    let use_native_video =
        s.uses_native_video_view && !s.current_is_audio && s.current_path.is_some() && !s.pip_open;

    let stage_content = if s.pip_open {
        pip_active_placeholder(s, t)
    } else if s.current_is_audio {
        audio_cover_stage(s, t)
    } else if use_native_video {
        // Real macOS interactive video: host VLC 4's native AVSampleBufferDisplayLayer
        // (VideoToolbox hardware decode + native HDR10/Dolby Vision/EDR) beneath Rune's
        // Metal UI layer so chrome, popovers, OSD, and modals composite cleanly on top.
        el().key("player-video-native")
            .w_full()
            .h_full()
            .inert()
            .native_view_under(&s.video_native_view)
    } else if s.current_path.is_none() {
        el().w_full()
            .h_full()
            .fill(Color::srgb(0x050506))
            .child(empty_player_overlay(t))
    } else {
        // Headless snapshot / fallback NativeSurface path
        let mut surface_box = el()
            .key("player-video-surface")
            .w_full()
            .h_full()
            .native_surface(&s.engine.surface, s.video_fit.as_surface_fit());

        match s.video_flip {
            VideoFlip::Horizontal => surface_box = surface_box.scale_xy(-1.0, 1.0),
            VideoFlip::Vertical => surface_box = surface_box.scale_xy(1.0, -1.0),
            VideoFlip::None => {}
        }
        if s.video_rotate_deg != 0 {
            surface_box = surface_box.rotate((s.video_rotate_deg as f32).to_radians());
        }
        let mut container = el()
            .w_full()
            .h_full()
            .fill(Color::srgb(0x050506))
            .clip_soft(0.0)
            .child(surface_box);

        // Live styled subtitle preview ONLY during headless demo reel captures (`ANSUZ_DEMO_BGRA_PATH`).
        if s.demo_reel.is_some() {
            if let Some(active_sub) = s.subtitle_tracks.iter().find(|st| st.selected) {
                let sample_line = match active_sub.language.as_deref() {
                    Some("es") => "Un amanecer radiante en el prado de primavera…",
                    Some("fr") => "Un matin lumineux dans la prairie ensoleillée…",
                    _ => "A bright morning in the sunlit spring meadow…",
                };
                let rgb = crate::persistence::subtitle_color_rgb(&s.settings.subtitle_color);
                let base_sz = if has_sidebars { 13.5 } else { 17.5 };
                let font_sz = (base_sz * s.sub_scale).clamp(11.0, 32.0);
                let weight = if s.settings.subtitle_bold { 700.0 } else { 500.0 };
                let bg_alpha = if s.settings.subtitle_bg_opacity > 0 {
                    (s.settings.subtitle_bg_opacity as f32 / 100.0).clamp(0.15, 0.92)
                } else {
                    0.42
                };
                let outline_border = match s.settings.subtitle_outline_thickness.as_str() {
                    "None" => 0.0,
                    "Thin" => 1.0,
                    "Thick" => 2.0,
                    _ => 1.2,
                };
                container = container.child(
                    el().absolute(0.0, 0.0)
                        .w_full()
                        .h_full()
                        .inert()
                        .pb(74.0)
                        .child(
                            col()
                                .w_full()
                                .h_full()
                                .justify_end()
                                .items_center()
                                .child(
                                    el().px(14.0)
                                        .py(6.0)
                                        .radius(6.0)
                                        .fill(Color::srgba_u8(0, 0, 0, (bg_alpha * 255.0) as u8))
                                        .border(
                                            outline_border,
                                            Color::srgba_u8(0, 0, 0, 184),
                                        )
                                        .child(
                                            text(sample_line)
                                                .font(TextStyle::new(font_sz, weight))
                                                .color(Color::srgb(rgb)),
                                        ),
                                ),
                        ),
                );
            }
        }
        container
    };

    // Transparent interaction overlay capturing click / double-click / right-click / scroll-wheel / pointer-move
    // cleanly over both the native AVSampleBufferDisplayLayer under-host and fallback NativeSurface.
    let stage_interact = el()
        .key("player-stage-interact")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .cursor(if hide_cursor {
            Cursor::Hidden
        } else {
            Cursor::Default
        })
        .on_pointer_move(|s: &mut AppState, _pt| {
            s.clear_chrome_hover();
            s.note_pointer_activity();
        })
        .on_wheel(|s: &mut AppState, ev: WheelEvent, _| s.handle_wheel_volume(ev.dy))
        .on_press(|s: &mut AppState| {
            s.note_pointer_activity();
            if s.active_popover.is_some() || s.context_menu.is_some() {
                s.active_popover = None;
                s.context_menu = None;
            } else {
                s.toggle_play_pause();
            }
        })
        .on_double_press(|s: &mut AppState, tx: &mut Tx| {
            if s.settings.double_click_fullscreen {
                s.clear_chrome_hover();
                s.note_pointer_activity();
                tx.toggle_full_screen();
            }
        })
        .on_secondary_press(|s: &mut AppState, pt, _| {
            s.active_popover = None;
            s.context_menu = Some(crate::state::ContextMenuPos { x: pt.x, y: pt.y });
        });

    // Center row: optional Compact Library Sidebar (left) | Video Stage (flex) | optional Inspector or Queue (right)
    let mut middle = row().w_full().grow(1.0).min_h(0.0);
    if s.compact_library_open {
        middle = middle.child(compact_library_sidebar(s, t));
    }

    let mut stage_wrap = el()
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .child(stage_content);

    if s.current_path.is_some() && !s.pip_open {
        stage_wrap = stage_wrap.child(stage_interact);
    }

    // Drag-and-drop visual banner
    if s.drop_hover_active {
        stage_wrap = stage_wrap.child(
            el().absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .center()
                .fill(Color::srgba(0x0B0B0CCC))
                .child(
                    col()
                        .px(28.0)
                        .py(20.0)
                        .radius(t.r_lg)
                        .fill(t.surface)
                        .border(2.0, t.accent)
                        .items_center()
                        .gap(8.0)
                        .child(icon(icons::vlc_rune(t.dark), 34.0))
                        .child(
                            text("Drop video, audio, or subtitle files")
                                .font(TextStyle::new(15.0, 600.0))
                                .color(t.text),
                        )
                        .child(
                            text("Media files play immediately · .srt / .ass / .vtt attach as subtitles")
                                .font(TextStyle::new(12.0, 400.0))
                                .color(t.text_secondary),
                        ),
                ),
        );
    }

    // Dismissible Error Banner (surfaces libVLC decode/network errors without disappearing after 1.6s)
    if let Some(err) = &s.last_error {
        let top_pad = if overlay_chrome && chrome_visible { 52.0 } else { 14.0 };
        stage_wrap = stage_wrap.child(
            row()
                .key("player-error-banner")
                .w_full()
                .justify_center()
                .absolute(0.0, top_pad)
                .px(16.0)
                .child(
                    row()
                        .px(14.0)
                        .py(8.0)
                        .gap(10.0)
                        .items_center()
                        .radius(t.r_md)
                        .fill(t.chrome_overlay)
                        .border(1.0, t.danger)
                        .backdrop_blur(14.0)
                        .on_press(|_: &mut AppState| {})
                        .child(
                            text(err)
                                .font(TextStyle::new(12.0, 500.0))
                                .color(t.text)
                                .truncate(),
                        )
                        .child(
                            el().key("error-dismiss-btn")
                                .role("button")
                                .label("Dismiss error")
                                .focusable(true)
                                .size(22.0, 22.0)
                                .center()
                                .radius(t.r_sm)
                                .hover(t.surface_hover)
                                .cursor(Cursor::Pointer)
                                .on_press(|s: &mut AppState| {
                                    s.last_error = None;
                                })
                                .child(icon(&icons::CLOSE, 11.0).color(t.text_secondary)),
                        ),
                ),
        );
    }

    // Centered Resume Prompt anchored at bottom-center right above bottom playback controls
    if let Some(rp) = &s.resume_prompt {
        let resume_ms = rp.position_ms;
        let bottom_pad = if overlay_chrome && chrome_visible {
            58.0
        } else {
            16.0
        };
        stage_wrap = stage_wrap.child(
            col()
                .key("player-resume-banner")
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .justify_end()
                .items_center()
                .pb(bottom_pad)
                .px(16.0)
                .child(
                    row()
                        .px(14.0)
                        .py(8.0)
                        .gap(12.0)
                        .items_center()
                        .radius(t.r_md)
                        .fill(t.chrome_overlay)
                        .border(1.0, t.border)
                        .backdrop_blur(14.0)
                        .on_press(|_: &mut AppState| {})
                        .child(
                            text(format!("Continue where you left off ({})?", format_time_ms(resume_ms)))
                                .font(TextStyle::new(12.5, 500.0))
                                .color(t.text),
                        )
                        .child(
                            el().key("resume-continue-btn")
                                .role("button")
                                .label("Continue from saved timestamp")
                                .focusable(true)
                                .px(10.0)
                                .py(4.0)
                                .radius(t.r_sm)
                                .fill(t.accent)
                                .cursor(Cursor::Pointer)
                                .on_press(move |s: &mut AppState| {
                                    s.seek_ms(resume_ms);
                                    s.resume_prompt = None;
                                    s.show_osd(format!("Resumed at {}", format_time_ms(resume_ms)), None);
                                })
                                .child(
                                    text("Continue")
                                        .font(TextStyle::new(12.0, 600.0))
                                        .color(t.accent_text),
                                ),
                        )
                        .child(
                            el().key("resume-dismiss-btn")
                                .role("button")
                                .label("Dismiss resume prompt")
                                .focusable(true)
                                .px(8.0)
                                .py(4.0)
                                .radius(t.r_sm)
                                .fill(t.surface_elevated)
                                .hover(t.surface_hover)
                                .cursor(Cursor::Pointer)
                                .on_press(|s: &mut AppState| {
                                    s.resume_prompt = None;
                                })
                                .child(
                                    text("Start Over")
                                        .font(TextStyle::new(12.0, 500.0))
                                        .color(t.text_secondary),
                                ),
                        ),
                ),
        );
    }

    // Shortcut-aware OSD pill (top-left, clear of top bar and never colliding with bottom Resume Banner)
    if let Some(osd) = &s.osd {
        let osd_y = if overlay_chrome && chrome_visible { 52.0 } else { 18.0 };
        let mut pill = row()
            .px(14.0)
            .py(7.0)
            .gap(8.0)
            .items_center()
            .radius(t.r_md)
            .fill(t.chrome_overlay)
            .border(1.0, t.border)
            .backdrop_blur(12.0)
            .child(
                text(&osd.text)
                    .font(TextStyle::new(12.5, 600.0))
                    .color(t.text),
            );
        if let Some(sc) = &osd.shortcut {
            pill = pill.child(
                el().px(6.0)
                    .py(2.0)
                    .radius(3.0)
                    .fill(t.surface_elevated)
                    .border(1.0, t.border)
                    .child(
                        text(sc)
                            .font(TextStyle::new(11.0, 600.0))
                            .color(t.accent),
                    ),
            );
        }
        stage_wrap = stage_wrap.child(
            el().key("player-osd-pill")
                .absolute(18.0, osd_y)
                .inert()
                .child(pill),
        );
    }

    middle = middle.child(stage_wrap);

    if let Some(tab) = s.inspector_tab {
        middle = middle.child(inspector_sidebar(s, tab, t));
    }
    if s.queue_open {
        middle = middle.child(queue_drawer(s, t));
    }

    // Mount floating quick popovers (App Menu, Audio, Subtitles) in overlay layer
    if let Some(pop) = s.active_popover {
        layer.push(quick_popover_overlay(s, cx, pop, t));
    }

    let mut root = col()
        .key("player-root")
        .w_full()
        .h_full()
        .fill(Color::srgb(0x050506))
        .cursor(if hide_cursor {
            Cursor::Hidden
        } else {
            Cursor::Default
        })
        .on_drop_hover(|s: &mut AppState, over, _| {
            s.drop_hover_active = over;
        })
        .on_drop_files(|s: &mut AppState, paths, _| {
            s.drop_hover_active = false;
            s.open_paths(paths);
        });

    if overlay_chrome {
        // Full-bleed playback stage: overlay top & bottom chrome only when visible so video
        // expands cleanly to 100% of the window when controls auto-hide!
        root = root.child(middle);
        if chrome_visible {
            root = root
                .child(
                    el().absolute(0.0, 0.0)
                        .w_full()
                        .child(top_bar(s, cx, t, true)),
                )
                .child(
                    col()
                        .absolute(0.0, 0.0)
                        .w_full()
                        .h_full()
                        .justify_end()
                        .child(bottom_controls(s, cx, t, true)),
                );
        }
        root
    } else {
        root.child(top_bar(s, cx, t, chrome_visible))
            .child(middle)
            .child(bottom_controls(s, cx, t, chrome_visible))
    }
}

fn pip_active_placeholder(s: &AppState, t: &VlcTokens) -> El {
    let title = if s.current_title.is_empty() {
        "Active Video".to_string()
    } else {
        s.current_title.clone()
    };
    col()
        .key("player-pip-placeholder")
        .w_full()
        .h_full()
        .center()
        .gap(14.0)
        .fill(t.canvas)
        .child(
            el().size(64.0, 64.0)
                .radius(14.0)
                .fill(t.surface_elevated)
                .border(1.0, t.border)
                .center()
                .child(icon(&icons::PIP, 28.0).color(t.accent)),
        )
        .child(
            col()
                .items_center()
                .gap(4.0)
                .child(
                    text("Playing in Picture-in-Picture")
                        .font(TextStyle::new(15.0, 600.0))
                        .color(t.text),
                )
                .child(
                    text(title)
                        .font(TextStyle::new(12.5, 400.0))
                        .color(t.text_secondary),
                ),
        )
        .child(
            el().key("player-pip-return-btn")
                .role("button")
                .label("Return video to main window")
                .focusable(true)
                .px(16.0)
                .py(8.0)
                .radius(t.r_md)
                .fill(t.accent)
                .cursor(Cursor::Pointer)
                .on_press(|s: &mut AppState, tx: &mut Tx| {
                    s.exit_pip(tx);
                })
                .child(
                    text("Return Video to Window")
                        .font(TextStyle::new(12.5, 600.0))
                        .color(t.accent_text),
                ),
        )
}

fn audio_cover_stage(s: &AppState, t: &VlcTokens) -> El {
    let title = if s.media_meta.title.is_empty() {
        s.current_title.clone()
    } else {
        s.media_meta.title.clone()
    };
    let subtitle = if !s.media_meta.artist.is_empty() {
        s.media_meta.artist.clone()
    } else if !s.current_folder.is_empty() {
        s.current_folder.clone()
    } else {
        "Audio Playback".into()
    };

    col()
        .w_full()
        .h_full()
        .center()
        .gap(18.0)
        .fill(t.canvas)
        .child(
            el().size(240.0, 240.0)
                .radius(12.0)
                .fill(t.surface_elevated)
                .border(1.0, t.border)
                .center()
                .child(icon(&icons::AUDIO_WAVE, 64.0).color(t.accent)),
        )
        .child(
            col()
                .items_center()
                .gap(4.0)
                .child(
                    text(title)
                        .font(TextStyle::new(18.0, 600.0))
                        .color(t.text),
                )
                .child(
                    text(subtitle)
                        .font(TextStyle::new(13.0, 400.0))
                        .color(t.text_secondary),
                ),
        )
}

fn empty_player_overlay(t: &VlcTokens) -> El {
    el().absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .child(
            col()
                .items_center()
                .gap(14.0)
                .child(icon(icons::vlc_rune(t.dark), 52.0))
                .child(
                    text("Drop a media file to play")
                        .font(TextStyle::new(15.0, 600.0))
                        .color(t.text),
                )
                .child(
                    row()
                        .gap(8.0)
                        .child(
                            el().key("empty-open-file")
                                .role("button")
                                .label("Open Media File")
                                .focusable(true)
                                .px(14.0)
                                .py(7.0)
                                .radius(t.r_md)
                                .fill(t.accent)
                                .cursor(Cursor::Pointer)
                                .on_press(|_: &mut AppState, tx: &mut Tx| {
                                    open_media_file_dialog(tx);
                                })
                                .child(
                                    text("Open File")
                                        .font(TextStyle::new(12.5, 600.0))
                                        .color(t.accent_text),
                                ),
                        )
                        .child(
                            el().key("empty-go-home")
                                .role("button")
                                .label("Browse Library")
                                .focusable(true)
                                .px(14.0)
                                .py(7.0)
                                .radius(t.r_md)
                                .fill(t.surface_elevated)
                                .border(1.0, t.border)
                                .hover(t.surface_hover)
                                .cursor(Cursor::Pointer)
                                .on_press(|s: &mut AppState| {
                                    s.view_mode = ViewMode::Home;
                                })
                                .child(
                                    text("Open Library")
                                        .font(TextStyle::new(12.5, 500.0))
                                        .color(t.text),
                                ),
                        ),
                ),
        )
}

fn quick_popover_overlay(
    s: &AppState,
    cx: &Cx<AppState>,
    pop: QuickPopover,
    t: &VlcTokens,
) -> El {
    let (win_w, win_h) = cx.window_size();

    // Transparent click-away backdrop + anchored card
    let backdrop = el()
        .key("quick-popover-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .on_press(|s: &mut AppState| {
            s.active_popover = None;
        });

    let card = match pop {
        QuickPopover::AppMenu => {
            let menu_w = 230.0_f32.min((win_w - 24.0).max(180.0));
            let inner_h = (256.0_f32).min((win_h - 68.0).max(120.0));
            let items = col()
                .key("app-menu-scroll")
                .w_full()
                .h(inner_h)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .gap(2.0)
                .child(menu_row("Open File…", "⌘O", t).on_press(|s: &mut AppState, tx: &mut Tx| {
                    s.active_popover = None;
                    open_media_file_dialog(tx);
                }))
                .child(menu_row("Open Folder…", "⌘⇧O", t).on_press(
                    |s: &mut AppState, tx: &mut Tx| {
                        s.active_popover = None;
                        open_folder_dialog(tx);
                    },
                ))
                .child(menu_row("Open Network Stream…", "⌘N", t).on_press(|s: &mut AppState| {
                    s.active_popover = None;
                    s.open_stream_open = true;
                }))
                .child(el().w_full().h(1.0).my(4.0).fill(t.border_subtle))
                .child(menu_row("Home Library", "⌘1", t).on_press(|s: &mut AppState| {
                    s.active_popover = None;
                    s.view_mode = ViewMode::Home;
                }))
                .child(menu_row("Keyboard Shortcuts", "⌘/", t).on_press(|s: &mut AppState| {
                    s.active_popover = None;
                    s.hotkeys_open = true;
                }))
                .child(menu_row("Settings…", "⌘,", t).on_press(|s: &mut AppState| {
                    s.active_popover = None;
                    s.settings_open = true;
                }))
                .child(el().w_full().h(1.0).my(4.0).fill(t.border_subtle))
                .child(menu_row("Hide Player UI", "⌘⇧H", t).on_press(|s: &mut AppState| {
                    s.active_popover = None;
                    s.toggle_ui_hidden();
                }));

            let panel = col()
                .key("app-menu-popover")
                .w(menu_w)
                .padding(6.0)
                .radius(t.r_md)
                .fill(t.surface)
                .border(1.0, t.border)
                .backdrop_blur(16.0)
                .on_press(|_: &mut AppState| {})
                .child(items);
            let left_x = (108.0_f32).min((win_w - menu_w - 12.0).max(12.0));
            el().absolute(left_x, 44.0).child(panel)
        }
        QuickPopover::Audio => {
            let pop_w = 292.0_f32.min((win_w - 24.0).max(200.0));
            let avail_lists_h = (win_h - 160.0).clamp(100.0, 320.0);
            let track_rows = s.audio_tracks.len().max(1);
            let dev_rows = s.audio_devices.len().max(1);
            let raw_track_h = (track_rows as f32) * 30.0;
            let raw_dev_h = (dev_rows as f32) * 30.0;
            let track_h = raw_track_h.min(avail_lists_h * 0.55).min(170.0);
            let dev_h = raw_dev_h.min((avail_lists_h - track_h).max(52.0)).min(150.0);

            let mut track_scroll = col()
                .key("audio-tracks-pop-scroll")
                .w_full()
                .h(track_h)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .gap(2.0);
            if s.audio_tracks.is_empty() {
                track_scroll = track_scroll.child(
                    text("No audio tracks")
                        .font(TextStyle::new(12.0, 400.0))
                        .color(t.text_muted),
                );
            } else {
                for track in &s.audio_tracks {
                    let id = track.id.clone();
                    let label = format!("{} ({})", track.name, track.codec);
                    track_scroll = track_scroll.child(
                        selectable_row(&label, track.selected, t).on_press(
                            move |s: &mut AppState| {
                                s.select_audio_track(Some(id.clone()));
                                s.active_popover = None;
                            },
                        ),
                    );
                }
            }

            let mut dev_scroll = col()
                .key("audio-devices-pop-scroll")
                .w_full()
                .h(dev_h)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .gap(2.0);
            if s.audio_devices.is_empty() {
                dev_scroll = dev_scroll.child(
                    text("System Default")
                        .font(TextStyle::new(12.0, 400.0))
                        .color(t.text_secondary),
                );
            } else {
                for dev in &s.audio_devices {
                    let dev_id = dev.id.clone();
                    let active = s.active_audio_device.as_deref() == Some(dev.id.as_str());
                    dev_scroll = dev_scroll.child(
                        selectable_row(&dev.description, active, t).on_press(
                            move |s: &mut AppState| {
                                s.select_audio_device(dev_id.clone());
                                s.active_popover = None;
                            },
                        ),
                    );
                }
            }

            let panel = col()
                .key("audio-quick-popover")
                .w(pop_w)
                .padding(10.0)
                .gap(6.0)
                .radius(t.r_md)
                .fill(t.surface)
                .border(1.0, t.border)
                .backdrop_blur(16.0)
                .on_press(|_: &mut AppState| {})
                .child(
                    text(format!("Audio Tracks ({})", s.audio_tracks.len()))
                        .font(TextStyle::new(11.0, 600.0))
                        .color(t.text_muted),
                )
                .child(track_scroll)
                .child(el().w_full().h(1.0).my(2.0).fill(t.border_subtle))
                .child(
                    text(format!(
                        "Output Device ({})",
                        s.settings.audio_output_module
                    ))
                    .font(TextStyle::new(11.0, 600.0))
                    .color(t.text_muted),
                )
                .child(dev_scroll);

            let right_pad = (76.0_f32).min((win_w - pop_w - 12.0).max(12.0));
            el().absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .pb(54.0)
                .pr(right_pad)
                .child(
                    col()
                        .w_full()
                        .h_full()
                        .justify_end()
                        .items_end()
                        .child(panel),
                )
        }
        QuickPopover::Subtitles => {
            let pop_w = 292.0_f32.min((win_w - 24.0).max(200.0));
            let max_list_h = (win_h - 160.0).clamp(100.0, 320.0);
            let total_rows = s.subtitle_tracks.len() + 1;
            let list_h = ((total_rows as f32) * 30.0).min(max_list_h);
            let mut list_scroll = col()
                .key("subtitles-pop-scroll")
                .w_full()
                .h(list_h)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .gap(2.0);

            let none_selected = !s.subtitle_tracks.iter().any(|st| st.selected);
            list_scroll = list_scroll.child(
                selectable_row("Off (Disabled)", none_selected, t).on_press(|s: &mut AppState| {
                    s.select_subtitle_track(None);
                    s.active_popover = None;
                }),
            );
            for track in &s.subtitle_tracks {
                let id = track.id.clone();
                list_scroll = list_scroll.child(
                    selectable_row(&track.name, track.selected, t).on_press(
                        move |s: &mut AppState| {
                            s.select_subtitle_track(Some(id.clone()));
                            s.active_popover = None;
                        },
                    ),
                );
            }

            let panel = col()
                .key("subtitles-quick-popover")
                .w(pop_w)
                .padding(10.0)
                .gap(6.0)
                .radius(t.r_md)
                .fill(t.surface)
                .border(1.0, t.border)
                .backdrop_blur(16.0)
                .on_press(|_: &mut AppState| {})
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(
                            text(format!("Subtitle Tracks ({})", s.subtitle_tracks.len()))
                                .font(TextStyle::new(11.0, 600.0))
                                .color(t.text_muted),
                        )
                        .child(if (total_rows as f32) * 30.0 > list_h {
                            text("Scroll ↕")
                                .font(TextStyle::new(10.0, 500.0))
                                .color(t.text_muted)
                        } else {
                            el()
                        }),
                )
                .child(list_scroll)
                .child(el().w_full().h(1.0).my(2.0).fill(t.border_subtle))
                .child(
                    menu_row("+ Load Subtitle File…", "", t).on_press(
                        |s: &mut AppState, tx: &mut Tx| {
                            s.active_popover = None;
                            open_subtitle_file_dialog(tx);
                        },
                    ),
                );

            let right_pad = (46.0_f32).min((win_w - pop_w - 12.0).max(12.0));
            el().absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .pb(54.0)
                .pr(right_pad)
                .child(
                    col()
                        .w_full()
                        .h_full()
                        .justify_end()
                        .items_end()
                        .child(panel),
                )
        }
    };

    el().absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .child(backdrop)
        .child(card)
}

fn menu_row(label: &str, shortcut: &str, t: &VlcTokens) -> El {
    let mut r = row()
        .w_full()
        .h(28.0)
        .px(8.0)
        .items_center()
        .justify_between()
        .radius(t.r_sm)
        .hover(t.surface_hover)
        .press(t.surface_active)
        .cursor(Cursor::Pointer)
        .child(
            text(label)
                .font(TextStyle::new(12.5, 400.0))
                .color(t.text),
        );
    if !shortcut.is_empty() {
        r = r.child(
            text(shortcut)
                .font(TextStyle::new(11.0, 500.0))
                .color(t.text_muted),
        );
    }
    r
}

fn selectable_row(label: &str, active: bool, t: &VlcTokens) -> El {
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
            Color::TRANSPARENT
        })
        .hover(t.surface_hover)
        .cursor(Cursor::Pointer)
        .child(
            el().size(6.0, 6.0)
                .radius(3.0)
                .fill(if active {
                    t.accent
                } else {
                    Color::TRANSPARENT
                }),
        )
        .child(
            text(label)
                .font(TextStyle::new(12.0, if active { 600.0 } else { 400.0 }))
                .color(if active { t.accent } else { t.text })
                .truncate(),
        )
}

pub fn open_media_file_dialog(tx: &mut Tx) {
    let opts = FileDialogOptions {
        title: "Open Media".into(),
        ..Default::default()
    };
    tx.open_files(opts, |s: &mut AppState, res, _| {
        if let Ok(Some(files)) = res {
            s.open_paths(&files);
        }
    });
}

pub fn open_folder_dialog(tx: &mut Tx) {
    let opts = FileDialogOptions {
        title: "Add Media Folder".into(),
        ..Default::default()
    };
    tx.open_folder(opts, |s: &mut AppState, res, _| {
        if let Ok(Some(folder)) = res {
            s.add_library_folder(folder);
        }
    });
}

pub fn open_subtitle_file_dialog(tx: &mut Tx) {
    let opts = FileDialogOptions {
        title: "Load Subtitle File".into(),
        ..Default::default()
    };
    tx.open_files(opts, |s: &mut AppState, res, _| {
        if let Ok(Some(files)) = res {
            for p in files {
                s.add_subtitle_file(p);
            }
            s.show_osd("Subtitle Loaded", None);
        }
    });
}

pub fn open_m3u_file_dialog(tx: &mut Tx) {
    let opts = FileDialogOptions {
        title: "Import M3U Playlist".into(),
        ..Default::default()
    };
    tx.open_files(opts, |s: &mut AppState, res, _| {
        if let Ok(Some(files)) = res {
            for p in files {
                s.import_m3u_file(&p);
            }
        }
    });
}
