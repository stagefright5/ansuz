use rune::{col, el, icon, row, text, Color, Cursor, Cx, El, Phase, TextStyle, Tx};

use crate::icons;
use crate::state::{AppState, QuickPopover, ViewMode};
use crate::theme::VlcTokens;

pub fn top_bar(s: &AppState, cx: &Cx<AppState>, t: &VlcTokens, visible: bool) -> El {
    let is_fs = cx.is_full_screen();
    let (win_w, _) = cx.window_size();
    let compact = win_w < 640.0;
    let left_inset = if is_fs { 12.0 } else { 76.0 };

    let title = if s.current_title.is_empty() {
        "Ansuz".to_string()
    } else {
        s.current_title.clone()
    };
    let folder = if s.current_folder.is_empty() {
        "Library".to_string()
    } else {
        s.current_folder.clone()
    };

    let menu_active = s.active_popover == Some(QuickPopover::AppMenu);

    let cone_btn = el()
        .key("top-cone-home")
        .role("button")
        .label("Home Library")
        .focusable(true)
        .size(28.0, 28.0)
        .center()
        .radius(t.r_sm)
        .hover(t.surface_hover)
        .press(t.surface_active)
        .cursor(Cursor::Pointer)
        .help("Go to Home Library")
        .on_press(|s: &mut AppState| {
            s.active_popover = None;
            s.context_menu = None;
            s.view_mode = ViewMode::Home;
        })
        .child(icon(icons::vlc_rune(t.dark), 19.0));

    let menu_btn = el()
        .key("top-menu-btn")
        .role("button")
        .label("Application menu")
        .focusable(true)
        .size(28.0, 28.0)
        .center()
        .radius(t.r_sm)
        .fill(if menu_active {
            t.surface_active
        } else {
            Color::TRANSPARENT
        })
        .hover(t.surface_hover)
        .press(t.surface_active)
        .cursor(Cursor::Pointer)
        .help("Media & App Menu")
        .on_press(|s: &mut AppState| {
            s.context_menu = None;
            s.active_popover = if s.active_popover == Some(QuickPopover::AppMenu) {
                None
            } else {
                Some(QuickPopover::AppMenu)
            };
        })
        .child(icon(&icons::MENU_DOTS, 16.0).color(if menu_active {
            t.accent
        } else {
            t.text_secondary
        }));

    let sidebar_btn = el()
        .key("top-library-toggle")
        .role("button")
        .label("Toggle compact library sidebar")
        .focusable(true)
        .size(28.0, 28.0)
        .center()
        .radius(t.r_sm)
        .fill(if s.compact_library_open {
            t.accent_soft
        } else {
            Color::TRANSPARENT
        })
        .hover(t.surface_hover)
        .press(t.surface_active)
        .cursor(Cursor::Pointer)
        .help("Toggle Library Sidebar (⌘L)")
        .on_press(|s: &mut AppState| {
            s.compact_library_open = !s.compact_library_open;
        })
        .child(icon(&icons::SIDEBAR, 15.0).color(if s.compact_library_open {
            t.accent
        } else {
            t.text_secondary
        }));

    let folder_chip = row()
        .key("top-folder-chip")
        .role("button")
        .label(format!("Open folder {folder} in library"))
        .focusable(true)
        .h(26.0)
        .px(8.0)
        .gap(6.0)
        .items_center()
        .radius(t.r_sm)
        .hover(t.surface_hover)
        .press(t.surface_active)
        .cursor(Cursor::Pointer)
        .help("Browse current folder in Library Sidebar")
        .on_press(move |s: &mut AppState| {
            if !s.current_folder.is_empty() {
                s.library_folder_filter = Some(s.current_folder.clone());
            }
            s.compact_library_open = true;
        })
        .child(icon(&icons::FOLDER, 14.0).color(t.text_secondary))
        .child(
            text(&folder)
                .font(TextStyle::new(12.0, 500.0))
                .color(t.text_secondary)
                .truncate(),
        );

    let mut left_group = row()
        .items_center()
        .gap(4.0)
        .child(cone_btn)
        .child(menu_btn);

    if !compact {
        left_group = left_group
            .child(el().w(1.0).h(14.0).mx(2.0).fill(t.border))
            .child(sidebar_btn)
            .child(folder_chip);
    }

    // Center draggable titlebar area
    let center_title = row()
        .key("top-title-drag")
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .center()
        .px(12.0)
        .on_drag(|_: &mut AppState, drag, tx: &mut Tx| {
            if drag.phase == Phase::Down {
                tx.drag_window();
            }
        })
        .on_double_press(|_: &mut AppState, tx: &mut Tx| {
            tx.toggle_full_screen();
        })
        .child(
            text(&title)
                .font(TextStyle::new(12.5, 500.0))
                .color(t.text)
                .truncate_middle(),
        );

    // Right window utilities (Compact PiP float size + Fullscreen)
    let pip_btn = el()
        .key("top-pip-btn")
        .role("button")
        .label("Toggle mini compact window")
        .focusable(true)
        .size(28.0, 28.0)
        .center()
        .radius(t.r_sm)
        .fill(if s.always_on_top {
            t.accent_soft
        } else {
            Color::TRANSPARENT
        })
        .hover(t.surface_hover)
        .press(t.surface_active)
        .cursor(Cursor::Pointer)
        .help("Compact Picture-in-Picture Mode")
        .on_press(|s: &mut AppState, tx: &mut Tx| {
            s.always_on_top = !s.always_on_top;
            if s.always_on_top {
                s.compact_library_open = false;
                s.queue_open = false;
                s.inspector_tab = None;
                tx.resize_window((520.0, 310.0));
                s.show_osd("Compact PiP Mode", None);
            } else {
                tx.resize_window((1280.0, 780.0));
                s.show_osd("Standard Window Size", None);
            }
        })
        .child(icon(&icons::PIP, 15.0).color(if s.always_on_top {
            t.accent
        } else {
            t.text_secondary
        }));

    let fs_btn = el()
        .key("top-fullscreen-btn")
        .role("button")
        .label("Toggle fullscreen")
        .focusable(true)
        .size(28.0, 28.0)
        .center()
        .radius(t.r_sm)
        .fill(if is_fs {
            t.accent_soft
        } else {
            Color::TRANSPARENT
        })
        .hover(t.surface_hover)
        .press(t.surface_active)
        .cursor(Cursor::Pointer)
        .help("Fullscreen (F)")
        .on_press(|s: &mut AppState, tx: &mut Tx| {
            tx.toggle_full_screen();
            s.show_osd("Toggle Fullscreen", Some("F"));
        })
        .child(icon(&icons::FULLSCREEN, 15.0).color(if is_fs {
            t.accent
        } else {
            t.text_secondary
        }));

    let right_group = row().items_center().gap(4.0).child(pip_btn).child(fs_btn);

    let bar = row()
        .key("player-top-bar")
        .w_full()
        .h(40.0)
        .pl(left_inset)
        .pr(12.0)
        .items_center()
        .fill(t.chrome_overlay)
        .border_sides([0.0, 0.0, 1.0, 0.0], t.border_subtle)
        .backdrop_blur(14.0)
        .opacity(if visible { 1.0 } else { 0.0 })
        .on_hover(|s: &mut AppState| {
            s.pointer_in_chrome = true;
            s.note_pointer_activity();
        })
        .child(left_group)
        .child(center_title)
        .child(right_group);

    col().w_full().child(bar)
}
