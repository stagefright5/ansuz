use rune::{col, el, row, text, Cursor, Cx, El, ScrollSpec, TextStyle, Tx};

use crate::state::{AppState, ContextMenuPos, InspectorTab, ViewMode};
use crate::theme::VlcTokens;
use crate::ui::player::{
    open_folder_dialog, open_media_file_dialog, open_subtitle_file_dialog,
};
use crate::vlc::PlaybackStatus;

/// Viewport-clamped, scrollable right-click context menu over the video stage,
/// including Juxtopposed's "Hide UI" option.
pub fn context_menu_overlay(
    s: &AppState,
    cx: &Cx<AppState>,
    pos: ContextMenuPos,
    t: &VlcTokens,
) -> El {
    let playing = matches!(s.status, PlaybackStatus::Playing);
    let (win_w, win_h) = cx.window_size();
    let menu_w = 236.0_f32.min((win_w - 24.0).max(180.0));
    let natural_inner_h = if s.store.playlists.is_empty() {
        511.0_f32
    } else {
        540.0_f32
    };
    let max_panel_h = (win_h - 24.0).max(140.0);
    let inner_h = natural_inner_h.min(max_panel_h - 12.0);
    let panel_h = inner_h + 12.0;

    let backdrop = el()
        .key("ctx-menu-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .on_press(|s: &mut AppState| s.context_menu = None)
        .on_secondary_press(|s: &mut AppState, _, _| s.context_menu = None);

    let items = col()
        .key("ctx-menu-scroll")
        .w_full()
        .h(inner_h)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .gap(2.0)
        .child(
            ctx_item(if playing { "Pause" } else { "Play" }, "Space", t).on_press(
                |s: &mut AppState| {
                    s.context_menu = None;
                    s.toggle_play_pause();
                },
            ),
        )
        .child(ctx_item("Stop", "", t).on_press(|s: &mut AppState| {
            s.context_menu = None;
            s.stop_playback();
        }))
        .child(divider(t))
        .child(
            ctx_item("Open File…", "⌘O", t).on_press(|s: &mut AppState, tx: &mut Tx| {
                s.context_menu = None;
                open_media_file_dialog(tx);
            }),
        )
        .child(
            ctx_item("Open Folder…", "⌘⇧O", t).on_press(|s: &mut AppState, tx: &mut Tx| {
                s.context_menu = None;
                open_folder_dialog(tx);
            }),
        )
        .child(
            ctx_item("Open Network Stream…", "⌘N", t).on_press(|s: &mut AppState| {
                s.context_menu = None;
                s.open_stream_open = true;
            }),
        )
        .child(divider(t))
        .child(
            ctx_item("Subtitles & Sync…", "⌘I", t).on_press(|s: &mut AppState| {
                s.context_menu = None;
                s.inspector_tab = Some(InspectorTab::Subtitles);
            }),
        )
        .child(
            ctx_item("Load Subtitle File…", "", t).on_press(|s: &mut AppState, tx: &mut Tx| {
                s.context_menu = None;
                open_subtitle_file_dialog(tx);
            }),
        )
        .child(
            ctx_item("Audio Track & Equalizer…", "", t).on_press(|s: &mut AppState| {
                s.context_menu = None;
                s.inspector_tab = Some(InspectorTab::Audio);
            }),
        )
        .child(
            ctx_item("Video Filters & Aspect…", "", t).on_press(|s: &mut AppState| {
                s.context_menu = None;
                s.inspector_tab = Some(InspectorTab::Video);
            }),
        )
        .child(divider(t))
        .child(
            ctx_item(
                if s.compact_library_open {
                    "Hide Library Sidebar"
                } else {
                    "Show Library Sidebar"
                },
                "⌘L",
                t,
            )
            .on_press(|s: &mut AppState| {
                s.context_menu = None;
                s.compact_library_open = !s.compact_library_open;
            }),
        )
        .child(
            ctx_item(
                if s.queue_open {
                    "Hide Queue"
                } else {
                    "Show Queue"
                },
                "⌘U",
                t,
            )
            .on_press(|s: &mut AppState| {
                s.context_menu = None;
                s.queue_open = !s.queue_open;
            }),
        )
        .child(
            ctx_item("Go to Home Library", "⌘1", t).on_press(|s: &mut AppState| {
                s.context_menu = None;
                s.view_mode = ViewMode::Home;
            }),
        )
        .child(if let Some(first_pl) = s.store.playlists.first() {
            let pid = first_pl.id.clone();
            let pname = first_pl.name.clone();
            ctx_item(&format!("Add to \"{pname}\""), "", t).on_press(move |s: &mut AppState| {
                s.context_menu = None;
                s.add_current_to_playlist(&pid);
            })
        } else {
            el()
        })
        .child(divider(t))
        .child(
            ctx_item(
                if s.pip_open {
                    "Exit Picture-in-Picture"
                } else {
                    "Picture-in-Picture"
                },
                "",
                t,
            )
            .on_press(|s: &mut AppState, tx: &mut Tx| {
                s.context_menu = None;
                s.toggle_pip(tx);
            }),
        )
        .child(
            ctx_item(
                if s.ui_hidden {
                    "Show Player UI"
                } else {
                    "Hide Player UI"
                },
                "⌘⇧H",
                t,
            )
            .on_press(|s: &mut AppState| {
                s.context_menu = None;
                s.toggle_ui_hidden();
            }),
        )
        .child(ctx_item("Settings…", "⌘,", t).on_press(|s: &mut AppState| {
            s.context_menu = None;
            s.settings_open = true;
        }));

    let panel = col()
        .key("ctx-menu-panel")
        .w(menu_w)
        .padding(6.0)
        .radius(t.r_md)
        .fill(t.surface)
        .border(1.0, t.border)
        .backdrop_blur(16.0)
        .on_press(|_: &mut AppState| {})
        .child(items);

    let x = pos.x.min((win_w - menu_w - 12.0).max(12.0)).max(12.0);
    let y = pos.y.min((win_h - panel_h - 12.0).max(12.0)).max(12.0);

    el().key("ctx-menu-root")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .child(backdrop)
        .child(el().absolute(x, y).child(panel))
}

fn ctx_item(label: &str, shortcut: &str, t: &VlcTokens) -> El {
    let mut r = row()
        .w_full()
        .h(27.0)
        .px(8.0)
        .items_center()
        .justify_between()
        .radius(t.r_sm)
        .hover(t.surface_hover)
        .press(t.surface_active)
        .cursor(Cursor::Pointer)
        .child(
            text(label)
                .font(TextStyle::new(12.0, 400.0))
                .color(t.text),
        );
    if !shortcut.is_empty() {
        r = r.child(
            text(shortcut)
                .font(TextStyle::new(10.5, 500.0))
                .color(t.text_muted),
        );
    }
    r
}

fn divider(t: &VlcTokens) -> El {
    el().w_full().h(1.0).my(3.0).fill(t.border_subtle)
}
