pub mod command_palette;
pub mod context_menu;
pub mod controls;
pub mod dialogs;
pub mod home;
pub mod inspector;
pub mod library_sidebar;
pub mod pip;
pub mod player;
pub mod queue;
pub mod settings;
pub mod top_bar;
pub mod volume;

use rune::{Cx, El};

use crate::state::{AppState, ViewMode};

pub fn root_view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let t = s.tokens(cx.system_dark());
    let mut layer: Vec<El> = Vec::new();

    let body = match s.view_mode {
        ViewMode::Home => home::home_view(s, cx, &t),
        ViewMode::Player => player::player_view(s, cx, &t, &mut layer),
    };

    if let Some(pos) = s.context_menu {
        layer.push(context_menu::context_menu_overlay(s, cx, pos, &t));
    }
    if s.open_stream_open {
        layer.push(dialogs::open_stream_modal(s, cx, &t));
    }
    if s.new_playlist_open {
        layer.push(dialogs::new_playlist_modal(s, &t));
    }
    if s.hotkeys_open {
        layer.push(dialogs::hotkeys_modal(&t));
    }
    if s.settings_open {
        layer.push(settings::settings_modal(s, cx, &t));
    }
    if s.command_palette.open {
        layer.push(command_palette::command_palette_overlay(s, cx, &t));
    }

    rune_kit::root(body, layer)
}
