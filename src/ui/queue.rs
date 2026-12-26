use rune::{col, el, icon, row, text, Color, Cursor, El, ScrollSpec, TextStyle, Tx};

use crate::icons;
use crate::state::{AppState, RepeatMode};
use crate::theme::VlcTokens;
use crate::ui::player::open_media_file_dialog;

pub fn queue_drawer(s: &AppState, t: &VlcTokens) -> El {
    let count = s.queue.len();
    let count_lbl = if count == 1 {
        "1 item".to_string()
    } else {
        format!("{count} items")
    };

    let header = row()
        .w_full()
        .h(40.0)
        .px(12.0)
        .items_center()
        .justify_between()
        .border_sides([0.0, 0.0, 1.0, 0.0], t.border_subtle)
        .child(
            row()
                .items_center()
                .gap(6.0)
                .child(
                    text("Queue")
                        .font(TextStyle::new(12.5, 600.0))
                        .color(t.text),
                )
                .child(
                    text(&count_lbl)
                        .font(TextStyle::new(11.0, 400.0))
                        .color(t.text_muted),
                ),
        )
        .child(
            row()
                .items_center()
                .gap(2.0)
                .child(
                    mini_icon_btn("queue-shuffle", "Shuffle queue", &icons::SHUFFLE, s.shuffle, t)
                        .help("Shuffle Queue")
                        .on_press(|s: &mut AppState| {
                            s.shuffle = !s.shuffle;
                            s.show_osd(
                                if s.shuffle { "Shuffle On" } else { "Shuffle Off" },
                                None,
                            );
                        }),
                )
                .child(
                    mini_icon_btn(
                        "queue-repeat",
                        s.repeat.label(),
                        &icons::REPEAT,
                        s.repeat != RepeatMode::Off,
                        t,
                    )
                    .help(s.repeat.label())
                    .on_press(|s: &mut AppState| {
                        s.repeat = s.repeat.next();
                        s.show_osd(s.repeat.label(), None);
                    }),
                )
                .child(
                    mini_icon_btn("queue-add", "Add files to queue", &icons::PLUS, false, t)
                        .help("Add Files to Queue")
                        .on_press(|_: &mut AppState, tx: &mut Tx| open_media_file_dialog(tx)),
                )
                .child(
                    mini_icon_btn("queue-close", "Close queue", &icons::CLOSE, false, t)
                        .on_press(|s: &mut AppState| s.queue_open = false),
                ),
        );

    let mut list = col()
        .key("queue-scroll")
        .grow(1.0)
        .min_h(0.0)
        .w_full()
        .scroll(ScrollSpec::default())
        .padding(8.0)
        .gap(4.0);

    if s.queue.is_empty() {
        list = list.child(
            col()
                .w_full()
                .py(32.0)
                .items_center()
                .gap(6.0)
                .child(icon(&icons::QUEUE, 26.0).color(t.text_muted))
                .child(
                    text("Queue is empty")
                        .font(TextStyle::new(12.5, 500.0))
                        .color(t.text_secondary),
                )
                .child(
                    text("Drag media here or click + in the library")
                        .font(TextStyle::new(11.0, 400.0))
                        .color(t.text_muted),
                ),
        );
    } else {
        let len = s.queue.len();
        for (idx, item) in s.queue.iter().enumerate() {
            let active = s.queue_index == Some(idx);
            let mut play_area = row()
                .key(format!("queue-play-{}", item.id))
                .grow(1.0)
                .min_w(0.0)
                .gap(8.0)
                .items_center()
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut AppState| s.play_queue_index(idx))
                .child(
                    el().w(16.0).center().child(if active {
                        icon(&icons::PLAY, 11.0).color(t.accent)
                    } else {
                        text(format!("{}", idx + 1))
                            .font(TextStyle::new(10.5, 500.0))
                            .color(t.text_muted)
                    }),
                )
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(1.0)
                        .child(
                            text(&item.title)
                                .font(TextStyle::new(12.0, if active { 600.0 } else { 400.0 }))
                                .color(if active { t.accent } else { t.text })
                                .truncate(),
                        )
                        .child(
                            text(&item.folder_name)
                                .font(TextStyle::new(10.5, 400.0))
                                .color(t.text_muted)
                                .truncate(),
                        ),
                );

            if !item.duration_label.is_empty() {
                play_area = play_area.child(
                    text(&item.duration_label)
                        .font(TextStyle::new(10.5, 500.0))
                        .color(t.text_muted),
                );
            }

            // Reorder & remove controls live as siblings of play_area so clicks never trigger playback
            let mut actions = row().items_center().gap(2.0);
            if idx > 0 {
                actions = actions.child(
                    el().key(format!("queue-up-{}", item.id))
                        .role("button")
                        .label("Move up")
                        .focusable(true)
                        .size(18.0, 18.0)
                        .center()
                        .radius(3.0)
                        .hover(t.surface_active)
                        .cursor(Cursor::Pointer)
                        .on_press(move |s: &mut AppState| s.move_queue_item(idx, idx - 1))
                        .child(
                            text("↑")
                                .font(TextStyle::new(10.5, 600.0))
                                .color(t.text_muted),
                        ),
                );
            }
            if idx + 1 < len {
                actions = actions.child(
                    el().key(format!("queue-down-{}", item.id))
                        .role("button")
                        .label("Move down")
                        .focusable(true)
                        .size(18.0, 18.0)
                        .center()
                        .radius(3.0)
                        .hover(t.surface_active)
                        .cursor(Cursor::Pointer)
                        .on_press(move |s: &mut AppState| s.move_queue_item(idx, idx + 1))
                        .child(
                            text("↓")
                                .font(TextStyle::new(10.5, 600.0))
                                .color(t.text_muted),
                        ),
                );
            }
            actions = actions.child(
                el().key(format!("queue-remove-{}", item.id))
                    .role("button")
                    .label("Remove from queue")
                    .focusable(true)
                    .size(18.0, 18.0)
                    .center()
                    .radius(3.0)
                    .hover(t.surface_active)
                    .cursor(Cursor::Pointer)
                    .on_press(move |s: &mut AppState| s.remove_queue_item(idx))
                    .child(icon(&icons::CLOSE, 10.0).color(t.text_muted)),
            );

            let row_el = row()
                .key(format!("queue-row-{}", item.id))
                .w_full()
                .px(8.0)
                .py(6.0)
                .gap(6.0)
                .items_center()
                .radius(t.r_sm)
                .fill(if active {
                    t.accent_soft
                } else {
                    Color::TRANSPARENT
                })
                .border(
                    1.0,
                    if active {
                        t.accent
                    } else {
                        Color::TRANSPARENT
                    },
                )
                .hover(t.surface_hover)
                .child(play_area)
                .child(actions);

            list = list.child(row_el);
        }
    }

    let footer = row()
        .w_full()
        .h(36.0)
        .px(10.0)
        .items_center()
        .justify_between()
        .border_sides([1.0, 0.0, 0.0, 0.0], t.border_subtle)
        .child(
            text(if s.repeat != RepeatMode::Off {
                s.repeat.label()
            } else if s.shuffle {
                "Shuffle active"
            } else {
                "Auto-advance enabled"
            })
            .font(TextStyle::new(10.5, 400.0))
            .color(t.text_muted),
        )
        .child(
            el().key("queue-clear-btn")
                .role("button")
                .label("Clear queue")
                .focusable(true)
                .px(8.0)
                .py(3.0)
                .radius(t.r_sm)
                .hover(t.surface_hover)
                .cursor(Cursor::Pointer)
                .on_press(|s: &mut AppState| {
                    s.queue.clear();
                    s.queue_index = None;
                })
                .child(
                    text("Clear")
                        .font(TextStyle::new(11.0, 500.0))
                        .color(t.text_secondary),
                ),
        );

    col()
        .key("player-queue-drawer")
        .w(292.0)
        .h_full()
        .fill(t.surface)
        .border_sides([0.0, 0.0, 0.0, 1.0], t.border)
        .child(header)
        .child(list)
        .child(footer)
}

fn mini_icon_btn(
    key: &'static str,
    label: &'static str,
    ic: &'static rune::Icon,
    active: bool,
    t: &VlcTokens,
) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .size(24.0, 24.0)
        .center()
        .radius(t.r_sm)
        .fill(if active {
            t.accent_soft
        } else {
            Color::TRANSPARENT
        })
        .hover(t.surface_hover)
        .cursor(Cursor::Pointer)
        .child(icon(ic, 13.0).color(if active { t.accent } else { t.text_secondary }))
}
