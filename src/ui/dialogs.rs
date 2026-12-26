use rune::{col, el, icon, row, text, text_input, Cursor, Cx, El, ScrollSpec, TextStyle};

use crate::icons;
use crate::state::AppState;
use crate::theme::VlcTokens;

/// Clean dedicated "Open Network Stream" dialog (separated from VLC's bloated all-in-one factory).
pub fn open_stream_modal(s: &AppState, cx: &Cx<AppState>, t: &VlcTokens) -> El {
    let (_, win_h) = cx.window_size();
    let max_body_h = (win_h - 140.0).clamp(120.0, 260.0);

    let backdrop = el()
        .key("stream-modal-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(t.chrome_scrim)
        .on_press(|s: &mut AppState| s.open_stream_open = false);

    let fields = col()
        .key("stream-modal-fields")
        .w_full()
        .h(144.0_f32.min(max_body_h))
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .gap(14.0)
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(
                    text("Stream URL (HTTP, HLS .m3u8, RTSP, RTMP)")
                        .font(TextStyle::new(11.5, 500.0))
                        .color(t.text_secondary),
                )
                .child(
                    row()
                        .w_full()
                        .h(34.0)
                        .px(10.0)
                        .items_center()
                        .radius(t.r_sm)
                        .fill(t.canvas)
                        .border(1.0, t.border)
                        .child(
                            text_input(&s.stream_url_input, TextStyle::new(12.5, 400.0))
                                .key("stream-url-field")
                                .label("Network stream URL")
                                .placeholder("https://example.com/live/master.m3u8", t.text_muted)
                                .color(t.text)
                                .w_full()
                                .on_edit(|s: &mut AppState| &mut s.stream_url_input)
                                .on_submit(|s: &mut AppState, _| s.submit_open_stream()),
                        ),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(
                    text("Display Name (optional)")
                        .font(TextStyle::new(11.5, 500.0))
                        .color(t.text_secondary),
                )
                .child(
                    row()
                        .w_full()
                        .h(34.0)
                        .px(10.0)
                        .items_center()
                        .radius(t.r_sm)
                        .fill(t.canvas)
                        .border(1.0, t.border)
                        .child(
                            text_input(&s.stream_name_input, TextStyle::new(12.5, 400.0))
                                .key("stream-name-field")
                                .label("Stream display name")
                                .placeholder("My Live Stream", t.text_muted)
                                .color(t.text)
                                .w_full()
                                .on_edit(|s: &mut AppState| &mut s.stream_name_input)
                                .on_submit(|s: &mut AppState, _| s.submit_open_stream()),
                        ),
                ),
        );

    let panel = col()
        .key("stream-modal-panel")
        .w(460.0)
        .max_w_full()
        .max_h_full()
        .padding(20.0)
        .gap(14.0)
        .radius(t.r_lg)
        .fill(t.surface)
        .border(1.0, t.border)
        .on_press(|_: &mut AppState| {})
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    row()
                        .items_center()
                        .gap(8.0)
                        .child(icon(&icons::NETWORK, 16.0).color(t.accent))
                        .child(
                            text("Open Network Stream")
                                .font(TextStyle::new(14.5, 600.0))
                                .color(t.text),
                        ),
                )
                .child(close_x(t).on_press(|s: &mut AppState| s.open_stream_open = false)),
        )
        .child(fields)
        .child(
            row()
                .w_full()
                .justify_end()
                .gap(8.0)
                .pt(4.0)
                .child(
                    modal_btn("Cancel", false, t)
                        .on_press(|s: &mut AppState| s.open_stream_open = false),
                )
                .child(
                    modal_btn("Play & Save", true, t)
                        .on_press(|s: &mut AppState| s.submit_open_stream()),
                ),
        );

    el().absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .padding(16.0)
        .child(backdrop)
        .child(panel)
}

/// Clean "New Playlist" dialog.
pub fn new_playlist_modal(s: &AppState, t: &VlcTokens) -> El {
    let backdrop = el()
        .key("playlist-modal-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(t.chrome_scrim)
        .on_press(|s: &mut AppState| s.new_playlist_open = false);

    let panel = col()
        .key("playlist-modal-panel")
        .w(400.0)
        .max_w_full()
        .max_h_full()
        .padding(20.0)
        .gap(14.0)
        .radius(t.r_lg)
        .fill(t.surface)
        .border(1.0, t.border)
        .on_press(|_: &mut AppState| {})
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    text("Create Playlist")
                        .font(TextStyle::new(14.5, 600.0))
                        .color(t.text),
                )
                .child(close_x(t).on_press(|s: &mut AppState| s.new_playlist_open = false)),
        )
        .child(
            row()
                .w_full()
                .h(34.0)
                .px(10.0)
                .items_center()
                .radius(t.r_sm)
                .fill(t.canvas)
                .border(1.0, t.border)
                .child(
                    text_input(&s.playlist_name_input, TextStyle::new(12.5, 400.0))
                        .key("playlist-name-field")
                        .label("Playlist name")
                        .placeholder("Playlist name…", t.text_muted)
                        .color(t.text)
                        .w_full()
                        .on_edit(|s: &mut AppState| &mut s.playlist_name_input)
                        .on_submit(|s: &mut AppState, _| s.submit_new_playlist()),
                ),
        )
        .child(
            row()
                .w_full()
                .justify_end()
                .gap(8.0)
                .child(
                    modal_btn("Cancel", false, t)
                        .on_press(|s: &mut AppState| s.new_playlist_open = false),
                )
                .child(
                    modal_btn("Create", true, t)
                        .on_press(|s: &mut AppState| s.submit_new_playlist()),
                ),
        );

    el().absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .padding(16.0)
        .child(backdrop)
        .child(panel)
}

/// Dedicated Keyboard Shortcuts dialog (pulled out of Settings per Juxtopposed's design).
pub fn hotkeys_modal(t: &VlcTokens) -> El {
    let bindings: &[(&str, &str)] = &[
        ("Command Palette (Deep Search & Drill-Down)", "⌘⇧P"),
        ("Play / Pause", "Space"),
        ("Seek Backward / Forward", "← / →"),
        ("Long Seek (±30 s)", "Shift + ← / →"),
        ("Volume Up / Down (up to 200%)", "↑ / ↓"),
        ("Mute / Unmute", "M"),
        ("Toggle Fullscreen", "F"),
        ("Next Frame (Single Step)", "E"),
        ("Playback Speed − / +", "[ / ]"),
        ("Reset Playback Speed (1.0×)", "="),
        ("Subtitle Delay −50 / +50 ms", "G / H"),
        ("Audio Delay −50 / +50 ms", "J / K"),
        ("Open Media File", "⌘O"),
        ("Add Folder to Library", "⌘⇧O"),
        ("Open Network Stream", "⌘N"),
        ("Toggle Home / Player", "⌘1"),
        ("Toggle Compact Library Sidebar", "⌘L"),
        ("Toggle Playback Queue", "⌘U"),
        ("Toggle 4-Tab Inspector", "⌘I"),
        ("Hide / Show Player UI", "⌘⇧H"),
        ("Open Settings", "⌘,"),
        ("Keyboard Shortcuts", "⌘/"),
        ("Close Dialog / Exit Fullscreen", "Esc"),
    ];

    let backdrop = el()
        .key("hotkeys-modal-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(t.chrome_scrim)
        .on_press(|s: &mut AppState| s.hotkeys_open = false);

    let mut list = col()
        .key("hotkeys-scroll")
        .grow(1.0)
        .min_h(0.0)
        .w_full()
        .scroll(ScrollSpec::default())
        .gap(4.0);

    for (action, key) in bindings {
        list = list.child(
            row()
                .w_full()
                .px(10.0)
                .py(7.0)
                .justify_between()
                .items_center()
                .radius(t.r_sm)
                .fill(t.canvas)
                .border(1.0, t.border_subtle)
                .child(
                    text(*action)
                        .font(TextStyle::new(12.0, 400.0))
                        .color(t.text),
                )
                .child(
                    el().px(8.0)
                        .py(3.0)
                        .radius(3.0)
                        .fill(t.surface_elevated)
                        .border(1.0, t.border)
                        .child(
                            text(*key)
                                .font(TextStyle::new(11.0, 600.0))
                                .color(t.accent),
                        ),
                ),
        );
    }

    let panel = col()
        .key("hotkeys-modal-panel")
        .w(500.0)
        .h(520.0)
        .max_w_full()
        .max_h_full()
        .padding(20.0)
        .gap(12.0)
        .radius(t.r_lg)
        .fill(t.surface)
        .border(1.0, t.border)
        .on_press(|_: &mut AppState| {})
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    row()
                        .items_center()
                        .gap(8.0)
                        .child(icon(&icons::KEYBOARD, 16.0).color(t.accent))
                        .child(
                            text("Keyboard Shortcuts")
                                .font(TextStyle::new(14.5, 600.0))
                                .color(t.text),
                        ),
                )
                .child(close_x(t).on_press(|s: &mut AppState| s.hotkeys_open = false)),
        )
        .child(list);

    el().absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .padding(16.0)
        .child(backdrop)
        .child(panel)
}

fn close_x(t: &VlcTokens) -> El {
    el().role("button")
        .label("Close dialog")
        .focusable(true)
        .size(26.0, 26.0)
        .center()
        .radius(t.r_sm)
        .hover(t.surface_hover)
        .cursor(Cursor::Pointer)
        .child(icon(&icons::CLOSE, 13.0).color(t.text_secondary))
}

fn modal_btn(label: &str, primary: bool, t: &VlcTokens) -> El {
    el().role("button")
        .label(label)
        .focusable(true)
        .h(30.0)
        .px(14.0)
        .center()
        .radius(t.r_sm)
        .fill(if primary {
            t.accent
        } else {
            t.surface_elevated
        })
        .border(1.0, if primary { t.accent } else { t.border })
        .hover(t.surface_hover)
        .cursor(Cursor::Pointer)
        .child(
            text(label)
                .font(TextStyle::new(12.0, if primary { 600.0 } else { 500.0 }))
                .color(if primary { t.accent_text } else { t.text }),
        )
}
