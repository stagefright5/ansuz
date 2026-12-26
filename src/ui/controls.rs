use rune::{el, icon, row, text, Color, Cursor, Cx, El, GridTrack, Phase, TextStyle, WheelEvent};

use crate::icons;
use crate::library::format_time_ms;
use crate::state::{AppState, InspectorTab, QuickPopover};
use crate::theme::VlcTokens;
use crate::vlc::PlaybackStatus;

pub fn bottom_controls(s: &AppState, cx: &Cx<AppState>, t: &VlcTokens, visible: bool) -> El {
    let (win_w, _) = cx.window_size();
    let compact = win_w < 680.0;
    let is_playing = matches!(s.status, PlaybackStatus::Playing);
    let pos = s.seeking_preview_pos.unwrap_or(s.position).clamp(0.0, 1.0);
    let display_ms = if s.seeking_preview_pos.is_some() && s.duration_ms > 0 {
        (pos * s.duration_ms as f64) as i64
    } else {
        s.time_ms
    };

    // Left cluster: Prev, signature Orange Play/Pause, Next, elapsed time
    let prev_btn = icon_ctrl(
        "ctrl-prev",
        "Previous item",
        &icons::PREV,
        14.0,
        false,
        t,
        "Previous",
    )
    .on_press(|s: &mut AppState| s.play_prev());

    let play_btn = el()
        .key("ctrl-play-pause")
        .role("button")
        .label(if is_playing { "Pause" } else { "Play" })
        .focusable(true)
        .size(34.0, 26.0)
        .center()
        .radius(t.r_sm)
        .fill(t.accent)
        .hover(Color {
            r: (t.accent.r * 1.08).min(1.0),
            g: (t.accent.g * 1.08).min(1.0),
            b: (t.accent.b * 1.08).min(1.0),
            a: 1.0,
        })
        .press(Color {
            r: t.accent.r * 0.90,
            g: t.accent.g * 0.90,
            b: t.accent.b * 0.90,
            a: 1.0,
        })
        .cursor(Cursor::Pointer)
        .help("Play / Pause (Space)")
        .on_press(|s: &mut AppState| s.toggle_play_pause())
        .child(
            icon(if is_playing { &icons::PAUSE } else { &icons::PLAY }, 14.0)
                .color(t.accent_text),
        );

    let next_btn = icon_ctrl(
        "ctrl-next",
        "Next item",
        &icons::NEXT,
        14.0,
        false,
        t,
        "Next",
    )
    .on_press(|s: &mut AppState| s.play_next());

    let elapsed_lbl = text(format_time_ms(display_ms))
        .key("ctrl-elapsed")
        .font(TextStyle::new(11.5, 500.0))
        .color(t.text_secondary)
        .px(4.0);

    let left_cluster = row()
        .items_center()
        .gap(4.0)
        .child(prev_btn)
        .child(play_btn)
        .child(next_btn)
        .child(elapsed_lbl);

    // Center: Juxtopposed's signature THICK rectangular seek bar (fluid 3-column grid)
    let seek_bar = thick_seek_bar(s, pos as f32, compact, t);

    // Right cluster: total duration, cone-shaped 0-200% volume, audio, subs, inspector, queue
    let duration_lbl = text(if s.duration_ms > 0 {
        format_time_ms(s.duration_ms)
    } else {
        "--:--".into()
    })
    .key("ctrl-duration")
    .font(TextStyle::new(11.5, 500.0))
    .color(t.text_muted)
    .px(4.0);

    let volume_widget = cone_volume_control(s, compact, t);

    let audio_active = s.active_popover == Some(QuickPopover::Audio);
    let audio_btn = icon_ctrl(
        "ctrl-audio-pop",
        "Audio tracks and output device",
        &icons::AUDIO_WAVE,
        15.0,
        audio_active,
        t,
        "Audio Tracks & Output",
    )
    .on_press(|s: &mut AppState| {
        s.context_menu = None;
        s.active_popover = if s.active_popover == Some(QuickPopover::Audio) {
            None
        } else {
            Some(QuickPopover::Audio)
        };
    });

    let subs_active = s.active_popover == Some(QuickPopover::Subtitles);
    let subs_btn = icon_ctrl(
        "ctrl-subs-pop",
        "Subtitle tracks",
        &icons::SUBTITLES,
        15.0,
        subs_active,
        t,
        "Subtitles",
    )
    .on_press(|s: &mut AppState| {
        s.context_menu = None;
        s.active_popover = if s.active_popover == Some(QuickPopover::Subtitles) {
            None
        } else {
            Some(QuickPopover::Subtitles)
        };
    });

    let inspector_active = s.inspector_tab.is_some();
    let inspector_btn = icon_ctrl(
        "ctrl-inspector-toggle",
        "Toggle media inspector sidebar",
        &icons::SLIDERS,
        15.0,
        inspector_active,
        t,
        "Subtitles, Audio, Video & Playback (⌘I)",
    )
    .on_press(|s: &mut AppState| {
        s.active_popover = None;
        s.inspector_tab = if s.inspector_tab.is_some() {
            None
        } else {
            Some(InspectorTab::Subtitles)
        };
    });

    let queue_btn = icon_ctrl(
        "ctrl-queue-toggle",
        "Toggle playback queue",
        &icons::QUEUE,
        15.0,
        s.queue_open,
        t,
        "Playback Queue (⌘U)",
    )
    .on_press(|s: &mut AppState| {
        s.active_popover = None;
        s.queue_open = !s.queue_open;
    });

    let mut right_cluster = row()
        .items_center()
        .gap(4.0)
        .child(duration_lbl)
        .child(volume_widget);

    if compact {
        right_cluster = right_cluster.child(subs_btn);
    } else {
        right_cluster = right_cluster
            .child(el().w(1.0).h(14.0).mx(2.0).fill(t.border))
            .child(audio_btn)
            .child(subs_btn)
            .child(inspector_btn)
            .child(queue_btn);
    }

    row()
        .key("player-bottom-bar")
        .w_full()
        .h(46.0)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .fill(t.chrome_overlay)
        .border_sides([1.0, 0.0, 0.0, 0.0], t.border_subtle)
        .backdrop_blur(14.0)
        .opacity(if visible { 1.0 } else { 0.0 })
        .on_hover(|s: &mut AppState| {
            s.pointer_in_chrome = true;
            s.note_pointer_activity();
        })
        .child(left_cluster)
        .child(seek_bar)
        .child(right_cluster)
}

fn icon_ctrl(
    key: &'static str,
    a11y_label: &'static str,
    ic: &'static rune::Icon,
    size: f32,
    active: bool,
    t: &VlcTokens,
    help: &'static str,
) -> El {
    el().key(key)
        .role("button")
        .label(a11y_label)
        .focusable(true)
        .size(28.0, 28.0)
        .center()
        .radius(t.r_sm)
        .fill(if active {
            t.accent_soft
        } else {
            Color::TRANSPARENT
        })
        .hover(t.surface_hover)
        .press(t.surface_active)
        .cursor(Cursor::Pointer)
        .help(help)
        .child(icon(ic, size).color(if active { t.accent } else { t.text_secondary }))
}

/// Juxtopposed's thick rectangular seek bar (12 pt track height, orange tint fill + crisp vertical playhead).
fn thick_seek_bar(s: &AppState, frac: f32, compact: bool, t: &VlcTokens) -> El {
    let frac = frac.clamp(0.0, 1.0);
    let knob_w = 4.0;
    let bar_h = 12.0;
    let hit_h = 28.0;
    let bar_y = (hit_h - bar_h) * 0.5;
    let lead_share = (frac * 2.0).max(0.0001);
    let trail_share = ((1.0 - frac).max(0.0) * 2.0).max(0.0001);

    let track_bg = if t.dark {
        Color::srgb(0x222227)
    } else {
        Color::srgb(0xDFDFE6)
    };
    let played_fill = Color {
        r: t.accent.r,
        g: t.accent.g,
        b: t.accent.b,
        a: if t.dark { 0.36 } else { 0.28 },
    };

    let mut container = el()
        .key("ctrl-seek-bar")
        .role("slider")
        .label("Playback timeline")
        .focusable(true)
        .grow(1.0)
        .min_w(if compact { 60.0 } else { 120.0 })
        .h(hit_h)
        .cursor(Cursor::Pointer)
        .grid_columns(&[
            GridTrack::new(0.0, lead_share),
            GridTrack::fixed(knob_w),
            GridTrack::new(0.0, trail_share),
        ])
        .on_drag(|s: &mut AppState, drag, _| {
            s.note_pointer_activity();
            let p = (drag.x / drag.w.max(1.0)).clamp(0.0, 1.0) as f64;
            match drag.phase {
                Phase::Down | Phase::Move => {
                    s.seeking_preview_pos = Some(p);
                    s.seek_pos(p);
                }
                Phase::Up => {
                    s.seeking_preview_pos = None;
                    s.seek_pos(p);
                }
            }
        })
        // Full track background
        .child(
            el().grid_place(0, 3, 0, 1)
                .h(bar_h)
                .mt(bar_y)
                .radius(3.0)
                .fill(track_bg)
                .border(1.0, t.border_subtle),
        )
        // Played portion fill (signature amber/orange tint)
        .child(
            el().grid_place(0, 1, 0, 1)
                .h(bar_h)
                .mt(bar_y)
                .radius(3.0)
                .fill(played_fill),
        )
        // Crisp vertical orange playhead bar
        .child(
            el().grid_place(1, 1, 0, 1)
                .w(knob_w)
                .h(bar_h + 4.0)
                .mt(bar_y - 2.0)
                .radius(2.0)
                .fill(t.accent),
        );

    // Optional A-B loop badge overlaid cleanly on the left
    if s.ab_loop_a.is_some() {
        let label = match (s.ab_loop_a, s.ab_loop_b) {
            (Some(a), Some(b)) => format!("A-B {}–{}", format_time_ms(a), format_time_ms(b)),
            (Some(a), None) => format!("A {}…", format_time_ms(a)),
            _ => String::new(),
        };
        container = container.child(
            el().absolute(6.0, 2.0)
                .px(5.0)
                .py(1.0)
                .radius(3.0)
                .fill(t.accent)
                .child(
                    text(label)
                        .font(TextStyle::new(9.5, 600.0))
                        .color(t.accent_text),
                ),
        );
    }

    container
}

/// Juxtopposed's cone-shaped horizontal volume bar (0–200% with classic green → yellow → red boost).
fn cone_volume_control(s: &AppState, compact: bool, t: &VlcTokens) -> El {
    let eff_vol = if s.muted { 0 } else { s.volume };
    let max_vol = if s.settings.allow_volume_boost_200 {
        200.0
    } else {
        100.0
    };
    let frac = (eff_vol as f32 / max_vol).clamp(0.0, 1.0);

    let mute_btn = el()
        .key("ctrl-mute-btn")
        .role("button")
        .label(if s.muted || s.volume == 0 {
            "Unmute"
        } else {
            "Mute"
        })
        .focusable(true)
        .size(26.0, 26.0)
        .center()
        .radius(t.r_sm)
        .hover(t.surface_hover)
        .press(t.surface_active)
        .cursor(Cursor::Pointer)
        .help("Mute / Unmute (M)")
        .on_press(|s: &mut AppState| s.toggle_mute(Some("M")))
        .child(
            icon(
                if s.muted || s.volume == 0 {
                    &icons::VOLUME_MUTE
                } else {
                    &icons::VOLUME
                },
                15.0,
            )
            .color(if s.muted {
                t.danger
            } else {
                t.text_secondary
            }),
        );

    // 14 tapered vertical bars forming a true rising cone silhouette
    const BARS: usize = 14;
    let empty_bar_col = if t.dark {
        Color::srgb(0x28282E)
    } else {
        Color::srgb(0xD4D4DC)
    };

    let mut cone = row()
        .key("ctrl-volume-cone")
        .role("slider")
        .label(format!("Volume {}%", eff_vol))
        .focusable(true)
        .w(if compact { 56.0 } else { 78.0 })
        .h(24.0)
        .px(2.0)
        .gap(1.5)
        .items_center()
        .cursor(Cursor::Pointer)
        .help(format!("Volume: {}% (drag or scroll up to {}%)", eff_vol, max_vol as i32))
        .on_wheel(|s: &mut AppState, ev: WheelEvent, _| s.handle_wheel_volume(ev.dy))
        .on_drag(|s: &mut AppState, drag, _| {
            s.note_pointer_activity();
            let f = (drag.x / drag.w.max(1.0)).clamp(0.0, 1.0);
            let max_v = if s.settings.allow_volume_boost_200 {
                200.0
            } else {
                100.0
            };
            let target = (f * max_v).round() as i32;
            s.set_volume(target, None);
        });

    for i in 0..BARS {
        let bar_pos = (i as f32 + 0.5) / BARS as f32;
        // Symmetrical horizontal cone: tapers linearly from 4 pt on left to 15 pt on right
        let bar_h = 4.0 + (i as f32 / (BARS - 1) as f32) * 11.0;
        let filled = frac > 0.0 && bar_pos <= frac + 0.02;
        let bar_vol = bar_pos * max_vol;
        let fill = if !filled {
            empty_bar_col
        } else if bar_vol <= 100.0 {
            t.vol_green
        } else if bar_vol <= 145.0 {
            t.vol_yellow
        } else {
            t.vol_red
        };
        cone = cone.child(
            el().grow(1.0)
                .h(bar_h)
                .radius(1.0)
                .fill(fill)
                .self_center(),
        );
    }

    let mut vol_row = row().items_center().gap(2.0).child(mute_btn).child(cone);

    // Fixed-width % readout prevents horizontal seek-bar jitter when crossing 100% <-> 101%
    if !compact {
        let pct_color = if s.muted || eff_vol == 0 {
            t.text_muted
        } else if eff_vol > 145 {
            t.vol_red
        } else if eff_vol > 100 {
            t.vol_yellow
        } else {
            t.text_muted
        };
        vol_row = vol_row.child(
            row()
                .w(34.0)
                .justify_end()
                .child(
                    text(format!("{eff_vol}%"))
                        .font(TextStyle::new(10.0, if eff_vol > 100 { 600.0 } else { 500.0 }))
                        .color(pct_color),
                ),
        );
    }

    vol_row
}
