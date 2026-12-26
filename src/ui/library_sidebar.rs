use rune::{col, el, icon, row, text, Color, Cursor, El, ScrollSpec, TextStyle, Tx};

use crate::icons;
use crate::state::{AppState, LibrarySection, ViewMode};
use crate::theme::VlcTokens;
use crate::ui::player::open_folder_dialog;

/// Compact in-player Library Sidebar (narrow icon rail + folder/episode tree)
/// matching Juxtopposed's `05_compact_library_705s.jpg` so you never leave the video.
pub fn compact_library_sidebar(s: &AppState, t: &VlcTokens) -> El {
    let nav_items: &[(LibrarySection, &'static rune::Icon, &'static str)] = &[
        (LibrarySection::Videos, &icons::VIDEO_FOLDER, "Videos"),
        (LibrarySection::Music, &icons::MUSIC_FOLDER, "Music"),
        (LibrarySection::Network, &icons::NETWORK, "Network Streams"),
        (LibrarySection::Playlists, &icons::QUEUE, "Playlists"),
        (LibrarySection::Recent, &icons::RECENT, "Recent"),
    ];

    let mut rail = col()
        .w(42.0)
        .h_full()
        .py(8.0)
        .gap(6.0)
        .items_center()
        .fill(t.canvas)
        .border_sides([0.0, 1.0, 0.0, 0.0], t.border_subtle);

    for &(sec, ic, tip) in nav_items {
        let on = s.library_section == sec
            || (sec == LibrarySection::Videos && s.library_section == LibrarySection::Home);
        rail = rail.child(
            el().key(format!("compact-rail-{tip}"))
                .role("button")
                .label(tip)
                .focusable(true)
                .size(30.0, 30.0)
                .center()
                .radius(t.r_sm)
                .fill(if on {
                    t.accent_soft
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.surface_hover)
                .cursor(Cursor::Pointer)
                .help(tip)
                .on_press(move |s: &mut AppState| {
                    s.library_section = sec;
                    s.library_folder_filter = None;
                })
                .child(icon(ic, 16.0).color(if on { t.accent } else { t.text_muted })),
        );
    }

    rail = rail.child(el().grow(1.0)).child(
        el().key("compact-rail-add-folder")
            .role("button")
            .label("Add media folder")
            .focusable(true)
            .size(30.0, 30.0)
            .center()
            .radius(t.r_sm)
            .hover(t.surface_hover)
            .cursor(Cursor::Pointer)
            .help("Add Folder to Library")
            .on_press(|_: &mut AppState, tx: &mut Tx| open_folder_dialog(tx))
            .child(icon(&icons::PLUS, 15.0).color(t.text_muted)),
    );

    let breadcrumb = match (&s.library_folder_filter, s.library_section) {
        (Some(f), _) => format!("All › {f}"),
        (None, LibrarySection::Videos | LibrarySection::Home) => "Videos".into(),
        (None, LibrarySection::Music) => "Music".into(),
        (None, LibrarySection::Network) => "Network Streams".into(),
        (None, LibrarySection::Playlists) => "Playlists".into(),
        (None, LibrarySection::Recent) => "Recent".into(),
        (None, LibrarySection::Pinned(i)) => s
            .store
            .pinned_folders
            .get(i)
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Pinned".into()),
    };

    let items = s.filtered_library_items();
    let item_count = if s.library_section == LibrarySection::Network {
        s.store.network_streams.len()
    } else {
        items.len()
    };

    let header = col()
        .w_full()
        .px(10.0)
        .py(8.0)
        .gap(6.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], t.border_subtle)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(
                    row()
                        .items_center()
                        .gap(4.0)
                        .min_w(0.0)
                        .grow(1.0)
                        .child(if s.library_folder_filter.is_some() {
                            el().role("button")
                                .label("Back to all folders")
                                .px(4.0)
                                .py(1.0)
                                .radius(3.0)
                                .hover(t.surface_hover)
                                .cursor(Cursor::Pointer)
                                .on_press(|s: &mut AppState| s.library_folder_filter = None)
                                .child(
                                    text("←")
                                        .font(TextStyle::new(11.5, 600.0))
                                        .color(t.text_secondary),
                                )
                        } else {
                            el()
                        })
                        .child(
                            text(&breadcrumb)
                                .font(TextStyle::new(12.0, 600.0))
                                .color(t.text)
                                .truncate(),
                        ),
                )
                .child(
                    el().key("compact-lib-expand")
                        .role("button")
                        .label("Open full library")
                        .focusable(true)
                        .size(22.0, 22.0)
                        .center()
                        .radius(t.r_sm)
                        .hover(t.surface_hover)
                        .cursor(Cursor::Pointer)
                        .help("Expand Full Library View")
                        .on_press(|s: &mut AppState| s.view_mode = ViewMode::Home)
                        .child(icon(&icons::EXPAND, 13.0).color(t.text_secondary)),
                ),
        )
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(
                    text(format!("{item_count} items"))
                        .font(TextStyle::new(10.5, 400.0))
                        .color(t.text_muted),
                )
                .child(
                    el().role("button")
                        .label("Cycle sort order")
                        .px(5.0)
                        .py(2.0)
                        .radius(3.0)
                        .hover(t.surface_hover)
                        .cursor(Cursor::Pointer)
                        .help(s.library_sort.label())
                        .on_press(|s: &mut AppState| s.library_sort = s.library_sort.next())
                        .child(
                            row()
                                .items_center()
                                .gap(4.0)
                                .child(icon(&icons::SORT, 11.0).color(t.text_muted))
                                .child(
                                    text(s.library_sort.label())
                                        .font(TextStyle::new(10.0, 500.0))
                                        .color(t.text_muted),
                                ),
                        ),
                ),
        );

    let mut list = col()
        .key("compact-lib-scroll")
        .grow(1.0)
        .min_h(0.0)
        .w_full()
        .scroll(ScrollSpec::default())
        .padding(6.0)
        .gap(2.0);

    if s.library_section == LibrarySection::Network {
        for st in &s.store.network_streams {
            let name = st.name.clone();
            let url = st.url.clone();
            let active = s.current_path.as_deref() == Some(st.url.as_str());
            list = list.child(
                row()
                    .key(format!("compact-stream-{}", st.id))
                    .w_full()
                    .px(8.0)
                    .py(6.0)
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
                    .on_press(move |s: &mut AppState| {
                        s.open_stream(name.clone(), url.clone(), false);
                    })
                    .child(icon(&icons::NETWORK, 13.0).color(if active {
                        t.accent
                    } else {
                        t.text_muted
                    }))
                    .child(
                        text(&st.name)
                            .font(TextStyle::new(11.5, if active { 600.0 } else { 400.0 }))
                            .color(if active { t.accent } else { t.text })
                            .truncate(),
                    ),
            );
        }
    } else if items.is_empty() {
        list = list.child(
            col()
                .w_full()
                .py(28.0)
                .px(10.0)
                .items_center()
                .gap(8.0)
                .child(
                    text("No media indexed yet")
                        .font(TextStyle::new(12.0, 500.0))
                        .color(t.text_secondary),
                )
                .child(
                    el().role("button")
                        .label("Add Folder")
                        .px(10.0)
                        .py(5.0)
                        .radius(t.r_sm)
                        .fill(t.accent)
                        .cursor(Cursor::Pointer)
                        .on_press(|_: &mut AppState, tx: &mut Tx| open_folder_dialog(tx))
                        .child(
                            text("+ Add Folder")
                                .font(TextStyle::new(11.5, 600.0))
                                .color(t.accent_text),
                        ),
                ),
        );
    } else {
        for (i, item) in items.iter().take(120).enumerate() {
            let active = s.current_path.as_deref() == Some(item.path.as_str());
            let play_item = item.clone();
            let enq_item = item.clone();
            let play_area = row()
                .grow(1.0)
                .min_w(0.0)
                .gap(8.0)
                .items_center()
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut AppState| s.play_library_item(&play_item))
                .child(
                    el().size(28.0, 18.0)
                        .radius(3.0)
                        .fill(t.surface_elevated)
                        .border(1.0, if active { t.accent } else { t.border_subtle })
                        .center()
                        .child(
                            icon(
                                if active {
                                    &icons::PLAY
                                } else {
                                    &icons::FILM
                                },
                                10.0,
                            )
                            .color(if active { t.accent } else { t.text_muted }),
                        ),
                )
                .child(
                    text(&item.title)
                        .grow(1.0)
                        .min_w(0.0)
                        .font(TextStyle::new(11.5, if active { 600.0 } else { 400.0 }))
                        .color(if active { t.accent } else { t.text })
                        .truncate(),
                );

            list = list.child(
                row()
                    .key(format!("compact-item-{i}"))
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
                    .hover(t.surface_hover)
                    .child(play_area)
                    .child(
                        el().key(format!("compact-enqueue-{i}"))
                            .role("button")
                            .label("Add to queue")
                            .focusable(true)
                            .size(20.0, 20.0)
                            .center()
                            .radius(3.0)
                            .hover(t.surface_active)
                            .cursor(Cursor::Pointer)
                            .help("Add to Queue")
                            .on_press(move |s: &mut AppState| s.enqueue_library_item(&enq_item))
                            .child(icon(&icons::PLUS, 11.0).color(t.text_muted)),
                    ),
            );
        }
    }

    row()
        .key("player-compact-library")
        .w(288.0)
        .h_full()
        .fill(t.surface)
        .border_sides([0.0, 1.0, 0.0, 0.0], t.border)
        .child(rail)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .child(header)
                .child(list),
        )
}
