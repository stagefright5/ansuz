use rune::{
    col, el, icon, row, text, Color, Cursor, Cx, El, GridTrack, MacTabbingMode, MacWindowOptions,
    Phase, SharedWindowSpec, TextStyle, Titlebar, Tx, WheelEvent, WindowOptions,
};

use crate::icons;
use crate::library::format_time_ms;
use crate::state::AppState;
use crate::theme::VlcTokens;
use crate::vlc::PlaybackStatus;

pub const PIP_WINDOW_KEY: &str = "ansuz-pip";

// AppKit NSWindowLevel & NSWindowCollectionBehavior constants (macOS).
const NS_FLOATING_WINDOW_LEVEL: isize = 3;
const NS_CAN_JOIN_ALL_SPACES: usize = 1 << 0;
const NS_FULL_SCREEN_AUXILIARY: usize = 1 << 8;
const NS_CAN_JOIN_ALL_APPLICATIONS: usize = 1 << 18;

/// Builds a detached, always-on-top, aspect-locked floating macOS Picture-in-Picture window
/// that shares [`AppState`] and hosts the live native video view seamlessly without restarting
/// playback or losing HDR, Spatial Audio, or subtitles.
pub fn pip_window_spec(s: &AppState) -> SharedWindowSpec<AppState> {
    let (ar_w, ar_h) = s.video_aspect_ratio();
    let pip_w: f32 = 480.0;
    let pip_h: f32 = (pip_w * (ar_h / ar_w)).clamp(180.0, 420.0);

    let options = WindowOptions::default()
        .transparent(true)
        .always_on_top(true)
        .resizable(true)
        .min_size((260.0, 146.0))
        .max_size((960.0, 540.0));

    let mac_opts = MacWindowOptions::default()
        .level(NS_FLOATING_WINDOW_LEVEL)
        .collection_behavior(
            NS_CAN_JOIN_ALL_SPACES | NS_FULL_SCREEN_AUXILIARY | NS_CAN_JOIN_ALL_APPLICATIONS,
        )
        .accepts_first_mouse(true)
        .tabbing_mode(MacTabbingMode::Disallowed);

    let title = if s.current_title.is_empty() {
        "Ansuz — Picture-in-Picture".to_string()
    } else {
        format!("{} — PiP", s.current_title)
    };

    let mut spec = SharedWindowSpec::new(PIP_WINDOW_KEY, title, (pip_w, pip_h), pip_view)
        .options(options)
        .titlebar(Titlebar::new(0.0).controls(false))
        .aspect_ratio((ar_w, ar_h))
        .color_scheme(s.color_scheme())
        .macos_window(mac_opts)
        .poll(crate::poll)
        .on_key_capture(crate::shortcuts::handle_pip_key_capture)
        .on_close(|s: &mut AppState, tx: &mut Tx| {
            s.on_pip_window_closed(tx);
        });

    if let Some(((ox, oy), (ww, wh))) = s.last_work_area {
        let margin = 24.0_f64;
        let x = ox + (ww as f64 - pip_w as f64 - margin).max(margin);
        let y = oy + (wh as f64 - pip_h as f64 - margin).max(margin);
        spec = spec.logical_position((x, y));
    }

    spec
}

/// Root view of the detached floating Picture-in-Picture window.
/// Note: Never apply `.clip_soft`, `.rotate`, or `.scale_xy` on any ancestor of
/// `El::native_view_under(&s.video_native_view)`.
pub fn pip_view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let t = s.tokens(cx.system_dark());
    let is_playing = matches!(s.status, PlaybackStatus::Playing);
    let show_hud = s.pip_hovered || !is_playing || s.current_is_audio;

    let stage = if s.current_is_audio {
        pip_audio_stage(s, &t)
    } else if s.uses_native_video_view && s.current_path.is_some() {
        el().key("pip-video-native")
            .w_full()
            .h_full()
            .inert()
            .native_view_under(&s.video_native_view)
    } else {
        el().key("pip-video-surface")
            .w_full()
            .h_full()
            .fill(Color::srgb(0x050506))
            .native_surface(&s.engine.surface, s.video_fit.as_surface_fit())
    };

    // Drag-anywhere + scroll-wheel volume surface (interactive overlay buttons sit above it).
    let interact = el()
        .key("pip-drag-surface")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .window_drag_only()
        .on_wheel(|s: &mut AppState, ev: WheelEvent, _| s.handle_wheel_volume(ev.dy));

    let mut root = el()
        .key("pip-root")
        .w_full()
        .h_full()
        .fill(if s.uses_native_video_view && !s.current_is_audio && s.current_path.is_some() {
            Color::TRANSPARENT
        } else {
            Color::srgb(0x050506)
        })
        .on_hover_change(|s: &mut AppState, inside, _| {
            s.pip_hovered = inside;
        })
        .child(stage)
        .child(interact);

    // Compact OSD pill (bottom-top clear of controls)
    if let Some(osd) = &s.osd {
        let top_y = if show_hud { 46.0 } else { 12.0 };
        root = root.child(
            el().key("pip-osd-pill")
                .absolute(12.0, top_y)
                .inert()
                .px(10.0)
                .py(5.0)
                .radius(t.r_md)
                .fill(t.chrome_overlay)
                .border(1.0, t.border)
                .backdrop_blur(12.0)
                .child(
                    text(&osd.text)
                        .font(TextStyle::new(11.5, 600.0))
                        .color(t.text),
                ),
        );
    }

    if show_hud {
        root = root.child(pip_hover_hud(s, is_playing, &t));
    }

    root
}

fn pip_hover_hud(s: &AppState, is_playing: bool, t: &VlcTokens) -> El {
    let pos = s.seeking_preview_pos.unwrap_or(s.position).clamp(0.0, 1.0) as f32;
    let display_ms = if s.seeking_preview_pos.is_some() && s.duration_ms > 0 {
        (pos as f64 * s.duration_ms as f64) as i64
    } else {
        s.time_ms
    };

    let close_btn = pip_icon_btn(
        "pip-close-btn",
        "Close Picture-in-Picture",
        &icons::CLOSE,
        12.0,
        "Close Picture-in-Picture (Esc)",
        t,
    )
    .on_press(|s: &mut AppState, tx: &mut Tx| s.exit_pip(tx));

    let restore_btn = pip_icon_btn(
        "pip-restore-btn",
        "Return video to main window",
        &icons::EXPAND,
        13.0,
        "Return Video to Main Window",
        t,
    )
    .on_press(|s: &mut AppState, tx: &mut Tx| s.exit_pip(tx));

    let top_row = row()
        .w_full()
        .px(10.0)
        .pt(10.0)
        .justify_between()
        .items_center()
        .child(close_btn)
        .child(restore_btn);

    let prev_btn = pip_icon_btn("pip-prev-btn", "Previous item", &icons::PREV, 14.0, "Previous", t)
        .on_press(|s: &mut AppState| s.play_prev());

    let play_btn = el()
        .key("pip-play-pause")
        .role("button")
        .label(if is_playing { "Pause" } else { "Play" })
        .focusable(true)
        .size(40.0, 32.0)
        .center()
        .radius(t.r_md)
        .fill(t.accent)
        .hover(Color {
            r: (t.accent.r * 1.08).min(1.0),
            g: (t.accent.g * 1.08).min(1.0),
            b: (t.accent.b * 1.08).min(1.0),
            a: 1.0,
        })
        .cursor(Cursor::Pointer)
        .help("Play / Pause (Space)")
        .on_press(|s: &mut AppState| s.toggle_play_pause())
        .child(
            icon(if is_playing { &icons::PAUSE } else { &icons::PLAY }, 16.0)
                .color(t.accent_text),
        );

    let next_btn = pip_icon_btn("pip-next-btn", "Next item", &icons::NEXT, 14.0, "Next", t)
        .on_press(|s: &mut AppState| s.play_next());

    let center_transport = row()
        .px(8.0)
        .py(6.0)
        .gap(8.0)
        .items_center()
        .radius(t.r_lg)
        .fill(Color::srgba(0x111114CC))
        .border(1.0, Color::srgba(0xFFFFFF22))
        .backdrop_blur(14.0)
        .child(prev_btn)
        .child(play_btn)
        .child(next_btn);

    let mute_btn = pip_icon_btn(
        "pip-mute-btn",
        if s.muted { "Unmute" } else { "Mute" },
        if s.muted || s.volume == 0 {
            &icons::VOLUME_MUTE
        } else {
            &icons::VOLUME
        },
        13.0,
        "Mute / Unmute (M)",
        t,
    )
    .on_press(|s: &mut AppState| s.toggle_mute(Some("M")));

    let lead_share = (pos * 2.0).max(0.0001);
    let trail_share = ((1.0 - pos).max(0.0) * 2.0).max(0.0001);
    let seek_bar = el()
        .key("pip-seek-bar")
        .role("slider")
        .label("Picture-in-Picture timeline")
        .focusable(true)
        .grow(1.0)
        .min_w(60.0)
        .h(20.0)
        .cursor(Cursor::Pointer)
        .grid_columns(&[
            GridTrack::new(0.0, lead_share),
            GridTrack::fixed(3.0),
            GridTrack::new(0.0, trail_share),
        ])
        .on_drag(|s: &mut AppState, drag, _| {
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
        .child(
            el().grid_place(0, 3, 0, 1)
                .h(6.0)
                .mt(7.0)
                .radius(3.0)
                .fill(Color::srgba(0xFFFFFF2A)),
        )
        .child(
            el().grid_place(0, 1, 0, 1)
                .h(6.0)
                .mt(7.0)
                .radius(3.0)
                .fill(Color {
                    r: t.accent.r,
                    g: t.accent.g,
                    b: t.accent.b,
                    a: 0.72,
                }),
        )
        .child(
            el().grid_place(1, 1, 0, 1)
                .w(3.0)
                .h(10.0)
                .mt(5.0)
                .radius(1.5)
                .fill(t.accent),
        );

    let bottom_row = row()
        .w_full()
        .px(10.0)
        .pb(10.0)
        .child(
            row()
                .w_full()
                .px(8.0)
                .py(5.0)
                .gap(8.0)
                .items_center()
                .radius(t.r_md)
                .fill(Color::srgba(0x111114CC))
                .border(1.0, Color::srgba(0xFFFFFF20))
                .backdrop_blur(14.0)
                .child(
                    text(format_time_ms(display_ms))
                        .font(TextStyle::new(10.5, 500.0))
                        .color(Color::srgb(0xE8E8EE)),
                )
                .child(seek_bar)
                .child(
                    text(if s.duration_ms > 0 {
                        format_time_ms(s.duration_ms)
                    } else {
                        "--:--".into()
                    })
                    .font(TextStyle::new(10.5, 500.0))
                    .color(Color::srgb(0xA4A4B0)),
                )
                .child(mute_btn),
        );

    col()
        .key("pip-hover-hud")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .justify_between()
        .items_center()
        .child(top_row)
        .child(center_transport)
        .child(bottom_row)
}

fn pip_icon_btn(
    key: &'static str,
    a11y_label: &'static str,
    ic: &'static rune::Icon,
    size: f32,
    help: &'static str,
    t: &VlcTokens,
) -> El {
    el().key(key)
        .role("button")
        .label(a11y_label)
        .focusable(true)
        .size(28.0, 28.0)
        .center()
        .radius(t.r_sm)
        .fill(Color::srgba(0x111114B8))
        .border(1.0, Color::srgba(0xFFFFFF20))
        .hover(Color::srgba(0x282830DD))
        .press(Color::srgba(0x34343EE6))
        .backdrop_blur(12.0)
        .cursor(Cursor::Pointer)
        .help(help)
        .child(icon(ic, size).color(Color::srgb(0xF2F2F5)))
}

fn pip_audio_stage(s: &AppState, t: &VlcTokens) -> El {
    let title = if s.media_meta.title.is_empty() {
        s.current_title.clone()
    } else {
        s.media_meta.title.clone()
    };
    col()
        .w_full()
        .h_full()
        .center()
        .gap(10.0)
        .padding(16.0)
        .fill(t.canvas)
        .child(
            el().size(64.0, 64.0)
                .radius(10.0)
                .fill(t.surface_elevated)
                .border(1.0, t.border)
                .center()
                .child(icon(&icons::AUDIO_WAVE, 30.0).color(t.accent)),
        )
        .child(
            text(title)
                .font(TextStyle::new(13.0, 600.0))
                .color(t.text)
                .truncate(),
        )
}
