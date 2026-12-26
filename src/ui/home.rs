use rune::{
    col, el, icon, row, text, text_input, Color, Cursor, Cx, El, GridTrack, Phase, ScrollSpec,
    TextEdit, TextStyle, Tx,
};

use crate::icons;
use crate::library::{format_time_ms, LibraryItem, MediaKind};
use crate::persistence::ResumeEntry;
use crate::state::{AppState, LibrarySection, LibraryViewStyle, ViewMode};
use crate::theme::VlcTokens;
use crate::ui::player::{open_folder_dialog, open_m3u_file_dialog, open_media_file_dialog};
use crate::vlc::PlaybackStatus;

/// Full Home & Library dashboard replacing VLC's empty cone startup screen
/// (matching Juxtopposed's `15_home_834s.jpg`).
pub fn home_view(s: &AppState, cx: &Cx<AppState>, t: &VlcTokens) -> El {
    let is_fs = cx.is_full_screen();
    let left_inset = if is_fs { 12.0 } else { 76.0 };

    // Top window bar
    let top_bar = row()
        .key("home-top-bar")
        .w_full()
        .h(42.0)
        .pl(left_inset)
        .pr(14.0)
        .items_center()
        .justify_between()
        .fill(t.surface)
        .border_sides([0.0, 0.0, 1.0, 0.0], t.border_subtle)
        .on_drag(|_: &mut AppState, drag, tx: &mut Tx| {
            if drag.phase == Phase::Down {
                tx.drag_window();
            }
        })
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(icon(icons::vlc_rune(t.dark), 20.0))
                .child(
                    text("Ansuz")
                        .font(TextStyle::new(13.0, 600.0))
                        .color(t.text),
                ),
        )
        .child(
            row()
                .items_center()
                .gap(6.0)
                .child(
                    action_btn("home-open-file", "Open File…", true, t)
                        .on_press(|_: &mut AppState, tx: &mut Tx| open_media_file_dialog(tx)),
                )
                .child(
                    action_btn("home-open-stream", "Stream URL", false, t)
                        .on_press(|s: &mut AppState| s.open_stream_open = true),
                )
                .child(
                    el().key("home-settings-btn")
                        .role("button")
                        .label("Open Settings")
                        .focusable(true)
                        .size(28.0, 28.0)
                        .center()
                        .radius(t.r_sm)
                        .hover(t.surface_hover)
                        .cursor(Cursor::Pointer)
                        .help("Settings (⌘,)")
                        .on_press(|s: &mut AppState| s.settings_open = true)
                        .child(icon(&icons::SETTINGS, 15.0).color(t.text_secondary)),
                ),
        );

    let sidebar = left_nav_rail(s, t);
    let main_area = main_library_pane(s, cx, t);

    let mut root = col()
        .key("home-root")
        .w_full()
        .h_full()
        .fill(t.canvas)
        .on_drop_files(|s: &mut AppState, paths, _| s.open_paths(paths))
        .child(top_bar)
        .child(
            row()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(sidebar)
                .child(main_area),
        );

    // Mini-player strip at bottom whenever a file is currently loaded
    if s.current_path.is_some() {
        root = root.child(mini_player_bar(s, t));
    }

    root
}

fn left_nav_rail(s: &AppState, t: &VlcTokens) -> El {
    let entries: &[(LibrarySection, &'static rune::Icon, &'static str)] = &[
        (LibrarySection::Home, &icons::HOME, "Home"),
        (LibrarySection::Videos, &icons::VIDEO_FOLDER, "Videos"),
        (LibrarySection::Music, &icons::MUSIC_FOLDER, "Music"),
        (LibrarySection::Network, &icons::NETWORK, "Network"),
        (LibrarySection::Playlists, &icons::QUEUE, "Playlists"),
        (LibrarySection::Recent, &icons::RECENT, "Recent"),
    ];

    let mut nav_scroll = col()
        .key("home-nav-scroll")
        .grow(1.0)
        .min_h(0.0)
        .w_full()
        .scroll(ScrollSpec::default())
        .gap(3.0);

    for &(sec, ic, label) in entries {
        let on = s.library_section == sec;
        nav_scroll = nav_scroll.child(
            row()
                .key(format!("nav-{label}"))
                .role("button")
                .label(label)
                .focusable(true)
                .w_full()
                .h(32.0)
                .px(10.0)
                .gap(10.0)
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
                    s.library_section = sec;
                    s.library_folder_filter = None;
                })
                .child(icon(ic, 15.0).color(if on { t.accent } else { t.text_secondary }))
                .child(
                    text(label)
                        .font(TextStyle::new(12.5, if on { 600.0 } else { 500.0 }))
                        .color(if on { t.accent } else { t.text }),
                ),
        );
    }

    // Pinned folders (scrolls cleanly with main nav if many folders are pinned)
    if !s.store.pinned_folders.is_empty() {
        nav_scroll = nav_scroll
            .child(el().w_full().h(1.0).my(6.0).fill(t.border_subtle))
            .child(
                text("PINNED")
                    .font(TextStyle::new(10.0, 600.0))
                    .color(t.text_muted)
                    .px(10.0)
                    .pb(2.0),
            );
        for (idx, folder) in s.store.pinned_folders.iter().enumerate() {
            let name = folder
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| folder.display().to_string());
            let on = s.library_section == LibrarySection::Pinned(idx);
            nav_scroll = nav_scroll.child(
                row()
                    .key(format!("nav-pin-{idx}"))
                    .role("button")
                    .label(name.clone())
                    .focusable(true)
                    .w_full()
                    .h(30.0)
                    .px(10.0)
                    .gap(8.0)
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
                        s.library_section = LibrarySection::Pinned(idx);
                        s.library_folder_filter = None;
                    })
                    .child(icon(&icons::FOLDER, 14.0).color(if on {
                        t.accent
                    } else {
                        t.text_muted
                    }))
                    .child(
                        text(name)
                            .font(TextStyle::new(12.0, if on { 600.0 } else { 400.0 }))
                            .color(if on { t.accent } else { t.text_secondary })
                            .truncate(),
                    ),
            );
        }
    }

    let footer = col()
        .w_full()
        .gap(3.0)
        .pt(6.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], t.border_subtle)
        .child(
            row()
                .key("nav-add-folder")
                .role("button")
                .label("Add Folder")
                .focusable(true)
                .w_full()
                .h(30.0)
                .px(10.0)
                .gap(8.0)
                .items_center()
                .radius(t.r_sm)
                .hover(t.surface_hover)
                .cursor(Cursor::Pointer)
                .on_press(|_: &mut AppState, tx: &mut Tx| open_folder_dialog(tx))
                .child(icon(&icons::PLUS, 14.0).color(t.text_muted))
                .child(
                    text("Add Folder")
                        .font(TextStyle::new(12.0, 500.0))
                        .color(t.text_secondary),
                ),
        )
        .child(
            row()
                .key("nav-new-playlist")
                .role("button")
                .label("New Playlist")
                .focusable(true)
                .w_full()
                .h(30.0)
                .px(10.0)
                .gap(8.0)
                .items_center()
                .radius(t.r_sm)
                .hover(t.surface_hover)
                .cursor(Cursor::Pointer)
                .on_press(|s: &mut AppState| s.new_playlist_open = true)
                .child(icon(&icons::PLUS, 14.0).color(t.text_muted))
                .child(
                    text("New Playlist")
                        .font(TextStyle::new(12.0, 500.0))
                        .color(t.text_secondary),
                ),
        )
        .child(
            row()
                .key("nav-shortcuts")
                .role("button")
                .label("Keyboard Shortcuts")
                .focusable(true)
                .w_full()
                .h(30.0)
                .px(10.0)
                .gap(8.0)
                .items_center()
                .radius(t.r_sm)
                .hover(t.surface_hover)
                .cursor(Cursor::Pointer)
                .on_press(|s: &mut AppState| s.hotkeys_open = true)
                .child(icon(&icons::KEYBOARD, 14.0).color(t.text_muted))
                .child(
                    text("Shortcuts")
                        .font(TextStyle::new(12.0, 400.0))
                        .color(t.text_muted),
                ),
        );

    col()
        .key("home-nav-rail")
        .w(208.0)
        .h_full()
        .padding(10.0)
        .gap(6.0)
        .fill(t.surface)
        .border_sides([0.0, 1.0, 0.0, 0.0], t.border_subtle)
        .child(nav_scroll)
        .child(footer)
}

fn main_library_pane(s: &AppState, cx: &Cx<AppState>, t: &VlcTokens) -> El {
    let (win_w, _) = cx.window_size();
    let grid_cols = (((win_w - 248.0).max(200.0) / 215.0).floor() as usize).clamp(2, 6);
    let search_w = 196.0_f32.min((win_w - 500.0).max(120.0));
    let section_title = match (&s.library_folder_filter, s.library_section) {
        (Some(f), _) => format!("Folders › {f}"),
        (None, LibrarySection::Home) => "Home".into(),
        (None, LibrarySection::Videos) => "Videos".into(),
        (None, LibrarySection::Music) => "Music".into(),
        (None, LibrarySection::Network) => "Network Streams".into(),
        (None, LibrarySection::Playlists) => "Playlists".into(),
        (None, LibrarySection::Recent) => "Recent Media".into(),
        (None, LibrarySection::Pinned(i)) => s
            .store
            .pinned_folders
            .get(i)
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Pinned Folder".into()),
    };

    let items = s.filtered_library_items();
    let count = if s.library_section == LibrarySection::Network {
        s.store.network_streams.len()
    } else if s.library_section == LibrarySection::Home {
        s.library_items.len()
    } else {
        items.len()
    };

    let toolbar = row()
        .w_full()
        .h(46.0)
        .px(20.0)
        .items_center()
        .justify_between()
        .border_sides([0.0, 0.0, 1.0, 0.0], t.border_subtle)
        .child(
            row()
                .items_center()
                .gap(10.0)
                .child(if s.library_folder_filter.is_some() {
                    el().role("button")
                        .label("Back")
                        .px(6.0)
                        .py(3.0)
                        .radius(t.r_sm)
                        .fill(t.surface_elevated)
                        .hover(t.surface_hover)
                        .cursor(Cursor::Pointer)
                        .on_press(|s: &mut AppState| s.library_folder_filter = None)
                        .child(text("← Back").font(TextStyle::new(11.5, 500.0)).color(t.text))
                } else {
                    el()
                })
                .child(
                    text(&section_title)
                        .font(TextStyle::new(14.5, 600.0))
                        .color(t.text),
                )
                .child(
                    text(format!("{count} items"))
                        .font(TextStyle::new(11.5, 400.0))
                        .color(t.text_muted),
                ),
        )
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(
                    row()
                        .key("lib-sort-btn")
                        .role("button")
                        .label(format!("Sort: {}", s.library_sort.label()))
                        .focusable(true)
                        .h(28.0)
                        .px(8.0)
                        .gap(5.0)
                        .items_center()
                        .radius(t.r_sm)
                        .fill(t.surface_elevated)
                        .border(1.0, t.border_subtle)
                        .hover(t.surface_hover)
                        .cursor(Cursor::Pointer)
                        .on_press(|s: &mut AppState| s.library_sort = s.library_sort.next())
                        .child(icon(&icons::SORT, 13.0).color(t.text_secondary))
                        .child(
                            text(s.library_sort.label())
                                .font(TextStyle::new(11.5, 500.0))
                                .color(t.text_secondary),
                        ),
                )
                .child(
                    el().key("lib-view-toggle")
                        .role("button")
                        .label("Toggle grid or list view")
                        .focusable(true)
                        .size(28.0, 28.0)
                        .center()
                        .radius(t.r_sm)
                        .fill(t.surface_elevated)
                        .border(1.0, t.border_subtle)
                        .hover(t.surface_hover)
                        .cursor(Cursor::Pointer)
                        .on_press(|s: &mut AppState| {
                            s.library_view_style = match s.library_view_style {
                                LibraryViewStyle::Grid => LibraryViewStyle::List,
                                LibraryViewStyle::List => LibraryViewStyle::Grid,
                            };
                        })
                        .child(
                            icon(
                                match s.library_view_style {
                                    LibraryViewStyle::Grid => &icons::GRID,
                                    LibraryViewStyle::List => &icons::LIST,
                                },
                                14.0,
                            )
                            .color(t.text_secondary),
                        ),
                )
                .child(
                    row()
                        .w(search_w)
                        .h(28.0)
                        .px(8.0)
                        .gap(6.0)
                        .items_center()
                        .radius(t.r_sm)
                        .fill(t.surface_elevated)
                        .border(1.0, t.border)
                        .child(icon(&icons::SEARCH, 13.0).color(t.text_muted))
                        .child(
                            text_input(&s.library_search, TextStyle::new(12.0, 400.0))
                                .key("lib-search-input")
                                .label("Search media")
                                .placeholder("Search media…", t.text_muted)
                                .color(t.text)
                                .grow(1.0)
                                .min_w(0.0)
                                .on_edit(|s: &mut AppState| &mut s.library_search),
                        )
                        .child(if !s.library_search.text.is_empty() {
                            el().key("lib-search-clear")
                                .role("button")
                                .label("Clear search")
                                .focusable(true)
                                .size(18.0, 18.0)
                                .center()
                                .radius(3.0)
                                .hover(t.surface_hover)
                                .cursor(Cursor::Pointer)
                                .on_press(|s: &mut AppState| {
                                    s.library_search = TextEdit::new("");
                                })
                                .child(icon(&icons::CLOSE, 10.0).color(t.text_muted))
                        } else {
                            el()
                        }),
                ),
        );

    let body = match s.library_section {
        LibrarySection::Home if s.library_folder_filter.is_none() && s.library_search.text.trim().is_empty() => {
            home_dashboard_content(s, t)
        }
        LibrarySection::Network => network_streams_content(s, t),
        LibrarySection::Playlists => playlists_content(s, &items, grid_cols, t),
        _ => media_browser_content(s, &items, grid_cols, t),
    };

    col()
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .child(toolbar)
        .child(
            col()
                .key("home-main-scroll")
                .grow(1.0)
                .min_h(0.0)
                .w_full()
                .scroll(ScrollSpec::default())
                .padding(20.0)
                .gap(24.0)
                .child(body),
        )
}

fn home_dashboard_content(s: &AppState, t: &VlcTokens) -> El {
    let mut content = col().w_full().gap(24.0);

    // 1. Continue Watching horizontal scrollable carousel
    let watching: Vec<&ResumeEntry> = s
        .store
        .recent
        .iter()
        .filter(|r| !r.is_audio)
        .take(12)
        .collect();
    if !watching.is_empty() {
        let mut cards = row()
            .key("home-cw-carousel")
            .w_full()
            .scroll_x()
            .scroll_x_wheel(true)
            .gap(14.0)
            .pb(4.0);
        for (i, entry) in watching.iter().enumerate() {
            cards = cards.child(continue_watching_card(i, entry, t));
        }
        content = content.child(
            col()
                .w_full()
                .gap(10.0)
                .child(carousel_header("Continue Watching", LibrarySection::Recent, t))
                .child(cards),
        );
    }

    // 2. Listen Again horizontal scrollable carousel
    let listening: Vec<&ResumeEntry> = s
        .store
        .recent
        .iter()
        .filter(|r| r.is_audio)
        .take(12)
        .collect();
    if !listening.is_empty() {
        let mut cards = row()
            .key("home-la-carousel")
            .w_full()
            .scroll_x()
            .scroll_x_wheel(true)
            .gap(14.0)
            .pb(4.0);
        for (i, entry) in listening.iter().enumerate() {
            cards = cards.child(listen_again_card(i, entry, t));
        }
        content = content.child(
            col()
                .w_full()
                .gap(10.0)
                .child(carousel_header("Listen Again", LibrarySection::Music, t))
                .child(cards),
        );
    }

    // 3. Frequently Visited Folders horizontal scrollable carousel
    let folders = s.distinct_folders();
    if !folders.is_empty() {
        let mut cards = row()
            .key("home-folders-carousel")
            .w_full()
            .scroll_x()
            .scroll_x_wheel(true)
            .gap(14.0)
            .pb(4.0);
        for (i, (folder, count)) in folders.iter().take(12).enumerate() {
            let fname = folder.clone();
            cards = cards.child(
                col()
                    .key(format!("home-folder-{i}"))
                    .role("button")
                    .label(format!("Open folder {folder}"))
                    .focusable(true)
                    .w(176.0)
                    .padding(14.0)
                    .gap(10.0)
                    .radius(t.r_md)
                    .fill(t.surface)
                    .border(1.0, t.border_subtle)
                    .hover(t.surface_hover)
                    .cursor(Cursor::Pointer)
                    .on_press(move |s: &mut AppState| {
                        s.library_section = LibrarySection::Videos;
                        s.library_folder_filter = Some(fname.clone());
                    })
                    .child(
                        el().w_full()
                            .h(72.0)
                            .radius(t.r_sm)
                            .fill(t.surface_elevated)
                            .center()
                            .child(icon(&icons::FOLDER, 28.0).color(t.accent)),
                    )
                    .child(
                        col()
                            .gap(2.0)
                            .child(
                                text(folder)
                                    .font(TextStyle::new(12.5, 600.0))
                                    .color(t.text)
                                    .truncate(),
                            )
                            .child(
                                text(if *count == 1 {
                                    "1 item".to_string()
                                } else {
                                    format!("{count} items")
                                })
                                    .font(TextStyle::new(11.0, 400.0))
                                    .color(t.text_muted),
                            ),
                    ),
            );
        }
        content = content.child(
            col()
                .w_full()
                .gap(10.0)
                .child(carousel_header(
                    "Frequently Visited Folders",
                    LibrarySection::Videos,
                    t,
                ))
                .child(cards),
        );
    }

    // Friendly empty onboarding card if the user hasn't added any local folders yet
    if watching.is_empty() && listening.is_empty() && folders.is_empty() {
        content = content.child(
            col()
                .w_full()
                .padding(36.0)
                .gap(14.0)
                .items_center()
                .radius(t.r_lg)
                .fill(t.surface)
                .border(1.0, t.border_subtle)
                .child(icon(icons::vlc_rune(t.dark), 48.0))
                .child(
                    text("Your media library, reimagined")
                        .font(TextStyle::new(17.0, 600.0))
                        .color(t.text),
                )
                .child(
                    text("Add your Movies, Shows, or Music folders — or drop any file right onto the window.")
                        .font(TextStyle::new(13.0, 400.0))
                        .color(t.text_secondary),
                )
                .child(
                    row()
                        .gap(10.0)
                        .pt(4.0)
                        .child(
                            action_btn("onboard-add-folder", "+ Add Media Folder", true, t)
                                .on_press(|_: &mut AppState, tx: &mut Tx| open_folder_dialog(tx)),
                        )
                        .child(
                            action_btn("onboard-open-file", "Open File…", false, t)
                                .on_press(|_: &mut AppState, tx: &mut Tx| open_media_file_dialog(tx)),
                        ),
                ),
        );
    }

    content
}

fn continue_watching_card(idx: usize, entry: &ResumeEntry, t: &VlcTokens) -> El {
    let prog = entry.progress();
    let path = entry.path.clone();
    let title = entry.title.clone();
    let folder = entry.folder_name.clone();
    let dur = format_time_ms(entry.duration_ms);
    let pos_lbl = format_time_ms(entry.position_ms);

    col()
        .key(format!("cw-card-{idx}"))
        .role("button")
        .label(format!("Continue watching {}", entry.title))
        .focusable(true)
        .w(236.0)
        .gap(8.0)
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut AppState| {
            let item = LibraryItem {
                path: path.clone(),
                file_path: Some(std::path::PathBuf::from(&path)),
                title: title.clone(),
                folder_name: folder.clone(),
                folder_path: None,
                kind: MediaKind::Video,
                size_bytes: 0,
                modified_epoch: 0,
                duration_label: dur.clone(),
            };
            s.play_library_item(&item);
        })
        .child(
            col()
                .w_full()
                .h(124.0)
                .radius(t.r_md)
                .fill(t.surface_elevated)
                .border(1.0, t.border_subtle)
                .hover(t.surface_hover)
                .justify_between()
                .clip_soft(0.0)
                .child(
                    row()
                        .w_full()
                        .padding(8.0)
                        .justify_between()
                        .child(
                            el().px(6.0)
                                .py(2.0)
                                .radius(3.0)
                                .fill(Color::srgba(0x0B0B0CCC))
                                .child(
                                    text(&entry.folder_name)
                                        .font(TextStyle::new(10.0, 500.0))
                                        .color(t.text_secondary),
                                ),
                        )
                        .child(
                            el().px(6.0)
                                .py(2.0)
                                .radius(3.0)
                                .fill(Color::srgba(0x0B0B0CCC))
                                .child(
                                    text(format!("{pos_lbl} / {}", format_time_ms(entry.duration_ms)))
                                        .font(TextStyle::new(10.0, 500.0))
                                        .color(t.text),
                                ),
                        ),
                )
                .child(
                    el().w_full()
                        .center()
                        .child(
                            el().size(34.0, 34.0)
                                .radius(t.r_md)
                                .fill(t.accent)
                                .center()
                                .child(icon(&icons::PLAY, 14.0).color(t.accent_text)),
                        ),
                )
                .child(
                    // Progress bar flush at bottom of thumbnail card
                    progress_strip(prog.max(0.04), 4.0, Color::srgba(0x00000099), t.accent),
                ),
        )
        .child(
            text(&entry.title)
                .font(TextStyle::new(12.0, 500.0))
                .color(t.text)
                .truncate(),
        )
}

fn listen_again_card(idx: usize, entry: &ResumeEntry, t: &VlcTokens) -> El {
    let path = entry.path.clone();
    let title = entry.title.clone();
    let folder = entry.folder_name.clone();
    let dur = format_time_ms(entry.duration_ms);

    col()
        .key(format!("la-card-{idx}"))
        .role("button")
        .label(format!("Listen to {}", entry.title))
        .focusable(true)
        .w(148.0)
        .gap(8.0)
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut AppState| {
            let item = LibraryItem {
                path: path.clone(),
                file_path: Some(std::path::PathBuf::from(&path)),
                title: title.clone(),
                folder_name: folder.clone(),
                folder_path: None,
                kind: MediaKind::Audio,
                size_bytes: 0,
                modified_epoch: 0,
                duration_label: dur.clone(),
            };
            s.play_library_item(&item);
        })
        .child(
            el().size(148.0, 148.0)
                .radius(t.r_md)
                .fill(t.surface)
                .border(1.0, t.border_subtle)
                .hover(t.surface_hover)
                .center()
                .child(icon(&icons::MUSIC_FOLDER, 36.0).color(t.accent)),
        )
        .child(
            col()
                .gap(2.0)
                .child(
                    text(&entry.title)
                        .font(TextStyle::new(12.0, 500.0))
                        .color(t.text)
                        .truncate(),
                )
                .child(
                    text(&entry.folder_name)
                        .font(TextStyle::new(11.0, 400.0))
                        .color(t.text_muted)
                        .truncate(),
                ),
        )
}

fn carousel_header(title: &str, target: LibrarySection, t: &VlcTokens) -> El {
    row()
        .items_center()
        .gap(6.0)
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut AppState| s.library_section = target)
        .child(
            text(title)
                .font(TextStyle::new(14.0, 600.0))
                .color(t.text),
        )
        .child(icon(&icons::CHEVRON_RIGHT, 14.0).color(t.text_muted))
}

fn network_streams_content(s: &AppState, t: &VlcTokens) -> El {
    let actions = row()
        .gap(8.0)
        .child(
            action_btn("net-add-stream", "+ Add Stream URL", true, t)
                .on_press(|s: &mut AppState| s.open_stream_open = true),
        )
        .child(
            action_btn("net-import-m3u", "Import .M3U / .M3U8…", false, t)
                .on_press(|_: &mut AppState, tx: &mut Tx| open_m3u_file_dialog(tx)),
        );

    let mut list = col().w_full().gap(6.0);
    for st in &s.store.network_streams {
        let name = st.name.clone();
        let url = st.url.clone();
        let del_id = st.id.clone();
        let play_area = row()
            .grow(1.0)
            .min_w(0.0)
            .gap(12.0)
            .items_center()
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut AppState| {
                s.open_stream(name.clone(), url.clone(), false);
            })
            .child(
                el().size(32.0, 32.0)
                    .radius(t.r_sm)
                    .fill(t.accent_soft)
                    .center()
                    .child(icon(&icons::NETWORK, 16.0).color(t.accent)),
            )
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(2.0)
                    .child(
                        text(&st.name)
                            .font(TextStyle::new(12.5, 600.0))
                            .color(t.text)
                            .truncate(),
                    )
                    .child(
                        text(&st.url)
                            .font(TextStyle::new(11.0, 400.0))
                            .color(t.text_muted)
                            .truncate(),
                    ),
            )
            .child(
                el().px(7.0)
                    .py(2.0)
                    .radius(3.0)
                    .fill(t.surface_elevated)
                    .child(
                        text(&st.group)
                            .font(TextStyle::new(10.5, 500.0))
                            .color(t.text_secondary),
                    ),
            );

        list = list.child(
            row()
                .key(format!("net-stream-{}", st.id))
                .w_full()
                .px(12.0)
                .py(10.0)
                .gap(10.0)
                .items_center()
                .radius(t.r_md)
                .fill(t.surface)
                .border(1.0, t.border_subtle)
                .hover(t.surface_hover)
                .child(play_area)
                .child(
                    el().key(format!("net-stream-del-{}", st.id))
                        .role("button")
                        .label("Delete stream")
                        .focusable(true)
                        .size(24.0, 24.0)
                        .center()
                        .radius(t.r_sm)
                        .hover(t.surface_active)
                        .cursor(Cursor::Pointer)
                        .on_press(move |s: &mut AppState| {
                            s.store.network_streams.retain(|x| x.id != del_id);
                            s.persist_library();
                        })
                        .child(icon(&icons::CLOSE, 12.0).color(t.text_muted)),
                ),
        );
    }

    col().w_full().gap(14.0).child(actions).child(list)
}

fn playlists_content(s: &AppState, items: &[LibraryItem], grid_cols: usize, t: &VlcTokens) -> El {
    let mut tab_strip = row()
        .key("pl-tabs-scroll")
        .grow(1.0)
        .min_w(0.0)
        .h(34.0)
        .scroll_x()
        .scroll_x_wheel(true)
        .gap(6.0)
        .items_center();
    let active_id = s
        .active_playlist_id
        .as_deref()
        .or_else(|| s.store.playlists.first().map(|p| p.id.as_str()));

    for pl in &s.store.playlists {
        let id = pl.id.clone();
        let on = active_id == Some(pl.id.as_str());
        tab_strip = tab_strip.child(
            el().role("button")
                .label(&pl.name)
                .focusable(true)
                .px(12.0)
                .py(6.0)
                .radius(t.r_sm)
                .fill(if on { t.accent_soft } else { t.surface })
                .border(1.0, if on { t.accent } else { t.border_subtle })
                .hover(t.surface_hover)
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut AppState| s.active_playlist_id = Some(id.clone()))
                .child(
                    text(format!("{} ({})", pl.name, pl.items.len()))
                        .font(TextStyle::new(12.0, if on { 600.0 } else { 500.0 }))
                        .color(if on { t.accent } else { t.text }),
                ),
        );
    }
    let tabs = row()
        .w_full()
        .gap(8.0)
        .items_center()
        .child(tab_strip)
        .child(
            action_btn("pl-create", "+ New Playlist", true, t)
                .on_press(|s: &mut AppState| s.new_playlist_open = true),
        );

    col()
        .w_full()
        .gap(14.0)
        .child(tabs)
        .child(media_browser_content(s, items, grid_cols, t))
}

fn media_browser_content(
    s: &AppState,
    items: &[LibraryItem],
    grid_cols: usize,
    t: &VlcTokens,
) -> El {
    if items.is_empty() {
        return col()
            .w_full()
            .py(40.0)
            .items_center()
            .gap(10.0)
            .child(
                text("No matching media files")
                    .font(TextStyle::new(14.0, 600.0))
                    .color(t.text_secondary),
            )
            .child(
                action_btn("browser-add-folder", "+ Add Folder", true, t)
                    .on_press(|_: &mut AppState, tx: &mut Tx| open_folder_dialog(tx)),
            );
    }

    match s.library_view_style {
        LibraryViewStyle::List => {
            let mut list = col().w_full().gap(4.0);
            for (i, item) in items.iter().take(200).enumerate() {
                let play_item = item.clone();
                let enq_item = item.clone();
                let watched = s.is_watched(&item.path);
                let play_area = row()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(12.0)
                    .items_center()
                    .cursor(Cursor::Pointer)
                    .on_press(move |s: &mut AppState| s.play_library_item(&play_item))
                    .child(
                        icon(
                            if item.kind == MediaKind::Audio {
                                &icons::AUDIO_WAVE
                            } else {
                                &icons::FILM
                            },
                            15.0,
                        )
                        .color(t.accent),
                    )
                    .child(
                        text(&item.title)
                            .grow(1.0)
                            .min_w(0.0)
                            .font(TextStyle::new(12.5, 500.0))
                            .color(t.text)
                            .truncate(),
                    )
                    .child(
                        text(&item.folder_name)
                            .font(TextStyle::new(11.5, 400.0))
                            .color(t.text_muted),
                    )
                    .child(if watched {
                        el().px(6.0)
                            .py(2.0)
                            .radius(3.0)
                            .fill(t.accent_soft)
                            .child(
                                text("Watched")
                                    .font(TextStyle::new(10.0, 600.0))
                                    .color(t.accent),
                            )
                    } else {
                        el()
                    })
                    .child(
                        text(&item.duration_label)
                            .font(TextStyle::new(11.5, 500.0))
                            .color(t.text_muted),
                    );

                list = list.child(
                    row()
                        .key(format!("lib-list-{i}"))
                        .w_full()
                        .px(12.0)
                        .py(8.0)
                        .gap(10.0)
                        .items_center()
                        .radius(t.r_sm)
                        .fill(t.surface)
                        .border(1.0, t.border_subtle)
                        .hover(t.surface_hover)
                        .child(play_area)
                        .child(
                            el().key(format!("lib-list-enq-{i}"))
                                .role("button")
                                .label("Add to queue")
                                .focusable(true)
                                .px(8.0)
                                .py(3.0)
                                .radius(t.r_sm)
                                .fill(t.surface_elevated)
                                .hover(t.surface_active)
                                .cursor(Cursor::Pointer)
                                .on_press(move |s: &mut AppState| {
                                    s.enqueue_library_item(&enq_item)
                                })
                                .child(
                                    text("+ Queue")
                                        .font(TextStyle::new(11.0, 500.0))
                                        .color(t.text_secondary),
                                ),
                        ),
                );
            }
            list
        }
        LibraryViewStyle::Grid => {
            let cols = grid_cols.max(1);
            let mut grid = col().w_full().gap(14.0);
            for (r_idx, chunk) in items.iter().take(120).collect::<Vec<_>>().chunks(cols).enumerate()
            {
                let mut r = row().key(format!("lib-grid-r-{r_idx}")).w_full().gap(14.0);
                for (c_idx, item) in chunk.iter().enumerate() {
                    let play_item = (*item).clone();
                    let play_title_item = (*item).clone();
                    let enq_item = (*item).clone();
                    let prog = s.progress_for(&item.path);
                    r = r.child(
                        col()
                            .key(format!("lib-card-{r_idx}-{c_idx}"))
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(6.0)
                            .child(
                                col()
                                    .w_full()
                                    .h(112.0)
                                    .radius(t.r_md)
                                    .fill(t.surface)
                                    .border(1.0, t.border_subtle)
                                    .hover(t.surface_hover)
                                    .justify_between()
                                    .clip_soft(0.0)
                                    .child(
                                        row()
                                            .w_full()
                                            .padding(6.0)
                                            .justify_between()
                                            .items_center()
                                            .child(
                                                text(&item.folder_name)
                                                    .grow(1.0)
                                                    .min_w(0.0)
                                                    .font(TextStyle::new(10.0, 500.0))
                                                    .color(t.text_muted)
                                                    .truncate(),
                                            )
                                            .child(
                                                el().key(format!("lib-card-enq-{r_idx}-{c_idx}"))
                                                    .role("button")
                                                    .label("Enqueue")
                                                    .focusable(true)
                                                    .size(20.0, 20.0)
                                                    .center()
                                                    .radius(3.0)
                                                    .fill(t.surface_elevated)
                                                    .hover(t.surface_active)
                                                    .cursor(Cursor::Pointer)
                                                    .on_press(move |s: &mut AppState| {
                                                        s.enqueue_library_item(&enq_item)
                                                    })
                                                    .child(icon(&icons::PLUS, 11.0).color(t.text)),
                                            ),
                                    )
                                    .child(
                                        el().w_full()
                                            .grow(1.0)
                                            .center()
                                            .cursor(Cursor::Pointer)
                                            .on_press(move |s: &mut AppState| {
                                                s.play_library_item(&play_item)
                                            })
                                            .child(
                                                icon(
                                                    if item.kind == MediaKind::Audio {
                                                        &icons::MUSIC_FOLDER
                                                    } else {
                                                        &icons::FILM
                                                    },
                                                    26.0,
                                                )
                                                .color(t.text_muted),
                                            ),
                                    )
                                    .child(if prog > 0.01 {
                                        progress_strip(prog, 3.5, t.surface_elevated, t.accent)
                                    } else {
                                        el().h(3.5)
                                    }),
                            )
                            .child(
                                el().w_full()
                                    .cursor(Cursor::Pointer)
                                    .on_press(move |s: &mut AppState| {
                                        s.play_library_item(&play_title_item)
                                    })
                                    .child(
                                        text(&item.title)
                                            .font(TextStyle::new(12.0, 500.0))
                                            .color(t.text)
                                            .truncate(),
                                    ),
                            ),
                    );
                }
                // Pad partial last row cleanly so cards keep uniform width
                for _ in chunk.len()..cols {
                    r = r.child(el().grow(1.0).min_w(0.0));
                }
                grid = grid.child(r);
            }
            grid
        }
    }
}

fn mini_player_bar(s: &AppState, t: &VlcTokens) -> El {
    let playing = matches!(s.status, PlaybackStatus::Playing);
    row()
        .key("home-mini-player")
        .w_full()
        .h(52.0)
        .px(16.0)
        .gap(14.0)
        .items_center()
        .fill(t.surface)
        .border_sides([1.0, 0.0, 0.0, 0.0], t.border)
        .child(
            el().role("button")
                .label(if playing { "Pause" } else { "Play" })
                .size(32.0, 28.0)
                .center()
                .radius(t.r_sm)
                .fill(t.accent)
                .cursor(Cursor::Pointer)
                .on_press(|s: &mut AppState| s.toggle_play_pause())
                .child(
                    icon(if playing { &icons::PAUSE } else { &icons::PLAY }, 13.0)
                        .color(t.accent_text),
                ),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .cursor(Cursor::Pointer)
                .on_press(|s: &mut AppState| s.view_mode = ViewMode::Player)
                .child(
                    text(&s.current_title)
                        .font(TextStyle::new(12.5, 600.0))
                        .color(t.text)
                        .truncate(),
                )
                .child(
                    text(format!(
                        "{} / {} · Click to return to player",
                        format_time_ms(s.time_ms),
                        format_time_ms(s.duration_ms)
                    ))
                    .font(TextStyle::new(11.0, 400.0))
                    .color(t.text_muted),
                ),
        )
        .child(
            action_btn("mini-return-player", "Return to Player", false, t)
                .on_press(|s: &mut AppState| s.view_mode = ViewMode::Player),
        )
}

fn progress_strip(frac: f32, h: f32, track: Color, fill: Color) -> El {
    let f = frac.clamp(0.001, 1.0);
    let rem = (1.0 - f).max(0.001);
    el().w_full()
        .h(h)
        .fill(track)
        .grid_columns(&[GridTrack::new(0.0, f), GridTrack::new(0.0, rem)])
        .child(el().grid_place(0, 1, 0, 1).h_full().fill(fill))
}

fn action_btn(key: &'static str, label: &str, primary: bool, t: &VlcTokens) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .h(28.0)
        .px(12.0)
        .center()
        .radius(t.r_sm)
        .fill(if primary {
            t.accent
        } else {
            t.surface_elevated
        })
        .border(
            1.0,
            if primary { t.accent } else { t.border },
        )
        .hover(if primary {
            Color {
                r: (t.accent.r * 1.08).min(1.0),
                g: (t.accent.g * 1.08).min(1.0),
                b: (t.accent.b * 1.08).min(1.0),
                a: 1.0,
            }
        } else {
            t.surface_hover
        })
        .cursor(Cursor::Pointer)
        .child(
            text(label)
                .font(TextStyle::new(12.0, if primary { 600.0 } else { 500.0 }))
                .color(if primary { t.accent_text } else { t.text }),
        )
}
