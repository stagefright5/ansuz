use rune::{Key, KeyEvent, MenuItem, Tx};

use crate::state::{AppState, InspectorTab, ViewMode};
use crate::theme::ThemeMode;
use crate::ui::player::{open_folder_dialog, open_media_file_dialog, open_subtitle_file_dialog};
use crate::vlc::EngineCommand;

/// Keyboard navigation & drill-down handler while the Command Palette is open.
pub fn handle_palette_key(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if !s.command_palette.open {
        return false;
    }
    if let Key::Command(ch) = ev.key {
        if ch.eq_ignore_ascii_case(&'p') && ev.mods.shift {
            s.close_command_palette();
            return true;
        }
    }
    match &ev.key {
        Key::Escape => {
            s.close_command_palette();
            true
        }
        Key::Down => {
            s.palette_move_selection(1, tx);
            true
        }
        Key::Up => {
            s.palette_move_selection(-1, tx);
            true
        }
        Key::Enter => {
            s.activate_palette_selected(tx);
            true
        }
        Key::Tab => {
            let entries = crate::palette::visible_entries(s);
            let idx = s.command_palette.selected.min(entries.len().saturating_sub(1));
            if let Some(entry) = entries.get(idx) {
                if let crate::palette::PaletteKind::Drill(node) = entry.kind {
                    s.palette_drill_into(node, tx);
                    return true;
                }
            }
            s.palette_move_selection(if ev.mods.shift { -1 } else { 1 }, tx);
            true
        }
        Key::Right if s.command_palette.query.text.is_empty() => {
            let entries = crate::palette::visible_entries(s);
            let idx = s.command_palette.selected.min(entries.len().saturating_sub(1));
            if let Some(entry) = entries.get(idx) {
                if let crate::palette::PaletteKind::Drill(node) = entry.kind {
                    s.palette_drill_into(node, tx);
                    return true;
                }
            }
            true
        }
        Key::Backspace
            if s.command_palette.query.text.is_empty() && !s.command_palette.path.is_empty() =>
        {
            s.palette_pop(tx);
            true
        }
        Key::Left
            if (ev.mods.cmd || s.command_palette.query.text.is_empty())
                && !s.command_palette.path.is_empty() =>
        {
            s.palette_pop(tx);
            true
        }
        _ => false,
    }
}

/// Shared media playback shortcuts for both the main window and the floating PiP window.
fn handle_playback_shortcut(
    s: &mut AppState,
    ev: &KeyEvent,
    tx: &mut Tx,
    allow_fullscreen: bool,
) -> bool {
    match &ev.key {
        Key::Text(txt) if txt == " " => {
            s.toggle_play_pause();
            true
        }
        Key::Left => {
            let secs = if ev.mods.shift {
                s.settings.long_jump_sec
            } else {
                s.settings.short_jump_sec
            };
            s.jump_ms(
                -(secs as i64) * 1000,
                Some(if ev.mods.shift { "⇧←" } else { "←" }),
            );
            true
        }
        Key::Right => {
            let secs = if ev.mods.shift {
                s.settings.long_jump_sec
            } else {
                s.settings.short_jump_sec
            };
            s.jump_ms(
                (secs as i64) * 1000,
                Some(if ev.mods.shift { "⇧→" } else { "→" }),
            );
            true
        }
        Key::Up => {
            s.set_volume(s.volume + 5, Some("↑"));
            true
        }
        Key::Down => {
            s.set_volume(s.volume - 5, Some("↓"));
            true
        }
        Key::Text(txt) => match txt.to_ascii_lowercase().as_str() {
            "m" => {
                s.toggle_mute(Some("M"));
                true
            }
            "f" if allow_fullscreen => {
                s.clear_chrome_hover();
                s.note_pointer_activity();
                tx.toggle_full_screen();
                s.show_osd("Toggle Fullscreen", Some("F"));
                true
            }
            "e" => {
                s.engine.send(EngineCommand::NextFrame);
                s.show_osd("Next Frame", Some("E"));
                true
            }
            "g" => {
                s.set_sub_delay_ms(s.sub_delay_ms - 50, Some("G"));
                true
            }
            "h" => {
                s.set_sub_delay_ms(s.sub_delay_ms + 50, Some("H"));
                true
            }
            "j" => {
                s.set_audio_delay_ms(s.audio_delay_ms - 50, Some("J"));
                true
            }
            "k" => {
                s.set_audio_delay_ms(s.audio_delay_ms + 50, Some("K"));
                true
            }
            "[" => {
                s.set_rate(s.rate - 0.1, Some("["));
                true
            }
            "]" => {
                s.set_rate(s.rate + 0.1, Some("]"));
                true
            }
            "=" => {
                s.set_rate(1.0, Some("="));
                true
            }
            _ => false,
        },
        _ => false,
    }
}

/// Key capture for the detached floating Picture-in-Picture window.
pub fn handle_pip_key_capture(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if let Key::Command(ch) = ev.key {
        if ch.eq_ignore_ascii_case(&'p') && ev.mods.shift {
            tx.focus_window("main");
            s.toggle_command_palette(tx);
            return true;
        }
    }
    if matches!(ev.key, Key::Escape) {
        s.exit_pip(tx);
        return true;
    }
    handle_playback_shortcut(s, ev, tx, false)
}

/// Window-wide key capture respecting focused text inputs (`tx.text_focused()`).
pub fn handle_key_capture(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    // ⌘⇧P toggles the deep Command Palette in ALL views, screens, and modals!
    if let Key::Command(ch) = ev.key {
        if ch.eq_ignore_ascii_case(&'p') && ev.mods.shift {
            s.toggle_command_palette(tx);
            return true;
        }
    }

    // When the Command Palette is open, capture navigation & drill-down keys while letting
    // ordinary text typing & clipboard shortcuts flow to the palette's search text_input.
    if s.command_palette.open {
        return handle_palette_key(s, ev, tx);
    }

    // Always handle Escape to dismiss overlays/modals or exit fullscreen
    if matches!(ev.key, Key::Escape) {
        if s.settings_open {
            s.settings_open = false;
            return true;
        }
        if s.hotkeys_open {
            s.hotkeys_open = false;
            return true;
        }
        if s.open_stream_open {
            s.open_stream_open = false;
            return true;
        }
        if s.new_playlist_open {
            s.new_playlist_open = false;
            return true;
        }
        if s.context_menu.is_some() {
            s.context_menu = None;
            return true;
        }
        if s.active_popover.is_some() {
            s.active_popover = None;
            return true;
        }
        if s.ui_hidden {
            s.toggle_ui_hidden();
            return true;
        }
        tx.set_full_screen(false);
        return false;
    }

    // Command shortcuts work even when inputs are unfocused (or globally except standard edit keys)
    if let Key::Command(ch) = ev.key {
        match ch {
            ',' => {
                s.settings_open = !s.settings_open;
                return true;
            }
            '/' => {
                s.hotkeys_open = !s.hotkeys_open;
                return true;
            }
            'o' if ev.mods.shift => {
                open_folder_dialog(tx);
                return true;
            }
            'o' => {
                open_media_file_dialog(tx);
                return true;
            }
            'n' => {
                s.open_stream_open = true;
                return true;
            }
            '1' => {
                s.view_mode = match s.view_mode {
                    ViewMode::Home => ViewMode::Player,
                    ViewMode::Player => ViewMode::Home,
                };
                return true;
            }
            'l' => {
                s.view_mode = ViewMode::Player;
                s.compact_library_open = !s.compact_library_open;
                return true;
            }
            'u' => {
                s.view_mode = ViewMode::Player;
                s.queue_open = !s.queue_open;
                return true;
            }
            'i' => {
                s.view_mode = ViewMode::Player;
                s.inspector_tab = if s.inspector_tab.is_some() {
                    None
                } else {
                    Some(InspectorTab::Subtitles)
                };
                return true;
            }
            'h' if ev.mods.shift => {
                s.toggle_ui_hidden();
                return true;
            }
            _ => {}
        }
    }

    // Do NOT intercept playback shortcuts while typing in search bars or dialogs!
    if tx.text_focused()
        || s.command_palette.open
        || s.settings_open
        || s.open_stream_open
        || s.new_playlist_open
        || s.hotkeys_open
    {
        return false;
    }

    // Intentionally do NOT reset pointer idle time on keyboard playback shortcuts:
    // volume/seek/mute OSD hints should appear and auto-dismiss without unhiding the
    // fullscreen mouse cursor.
    handle_playback_shortcut(s, ev, tx, true)
}

/// Native macOS application menu bar (`Ansuz`, `File`, `Playback`, `View`).
pub fn native_menu_items() -> Vec<MenuItem<AppState>> {
    vec![
        MenuItem::with_action("Command Palette…", |s: &mut AppState, tx| {
            s.toggle_command_palette(tx);
        })
        .id("app-command-palette"),
        MenuItem::with_action("Settings…", |s: &mut AppState, _| {
            s.settings_open = true;
        })
        .id("app-settings"),
        MenuItem::with_action("Keyboard Shortcuts", |s: &mut AppState, _| {
            s.hotkeys_open = true;
        })
        .id("app-shortcuts"),
        MenuItem::separator(),
        MenuItem::submenu(
            "File",
            [
                MenuItem::with_action("Open Media File…", |_: &mut AppState, tx| {
                    open_media_file_dialog(tx);
                })
                .id("file-open"),
                MenuItem::with_action("Add Folder to Library…", |_: &mut AppState, tx| {
                    open_folder_dialog(tx);
                })
                .id("file-open-folder"),
                MenuItem::with_action("Open Network Stream…", |s: &mut AppState, _| {
                    s.open_stream_open = true;
                })
                .id("file-open-stream"),
                MenuItem::separator(),
                MenuItem::with_action("Load Subtitle File…", |_: &mut AppState, tx| {
                    open_subtitle_file_dialog(tx);
                })
                .id("file-load-sub"),
            ],
        )
        .id("menu-file"),
        MenuItem::submenu(
            "Playback",
            [
                MenuItem::with_action("Play / Pause", |s: &mut AppState, _| {
                    s.toggle_play_pause();
                })
                .id("pb-toggle"),
                MenuItem::with_action("Stop", |s: &mut AppState, _| {
                    s.stop_playback();
                })
                .id("pb-stop"),
                MenuItem::separator(),
                MenuItem::with_action("Previous Item", |s: &mut AppState, _| {
                    s.play_prev();
                })
                .id("pb-prev"),
                MenuItem::with_action("Next Item", |s: &mut AppState, _| {
                    s.play_next();
                })
                .id("pb-next"),
                MenuItem::separator(),
                MenuItem::with_action("Speed 1.0× (Normal)", |s: &mut AppState, _| {
                    s.set_rate(1.0, Some("="));
                })
                .id("pb-rate-normal"),
                MenuItem::with_action("Speed 1.5×", |s: &mut AppState, _| {
                    s.set_rate(1.5, None);
                })
                .id("pb-rate-fast"),
            ],
        )
        .id("menu-playback"),
        MenuItem::submenu(
            "View",
            [
                MenuItem::with_action("Home Library", |s: &mut AppState, _| {
                    s.view_mode = ViewMode::Home;
                })
                .id("view-home"),
                MenuItem::with_action("Player Stage", |s: &mut AppState, _| {
                    s.view_mode = ViewMode::Player;
                })
                .id("view-player"),
                MenuItem::separator(),
                MenuItem::with_action("Toggle Compact Library", |s: &mut AppState, _| {
                    s.view_mode = ViewMode::Player;
                    s.compact_library_open = !s.compact_library_open;
                })
                .id("view-compact-lib"),
                MenuItem::with_action("Toggle Inspector", |s: &mut AppState, _| {
                    s.view_mode = ViewMode::Player;
                    s.inspector_tab = if s.inspector_tab.is_some() {
                        None
                    } else {
                        Some(InspectorTab::Subtitles)
                    };
                })
                .id("view-inspector"),
                MenuItem::with_action("Toggle Queue", |s: &mut AppState, _| {
                    s.view_mode = ViewMode::Player;
                    s.queue_open = !s.queue_open;
                })
                .id("view-queue"),
                MenuItem::separator(),
                MenuItem::with_action("Dark Theme", |s: &mut AppState, tx| {
                    s.set_theme_mode(ThemeMode::Dark, tx);
                })
                .id("view-theme-dark"),
                MenuItem::with_action("Light Theme", |s: &mut AppState, tx| {
                    s.set_theme_mode(ThemeMode::Light, tx);
                })
                .id("view-theme-light"),
                MenuItem::separator(),
                MenuItem::with_action("Picture-in-Picture", |s: &mut AppState, tx| {
                    s.toggle_pip(tx);
                })
                .id("view-pip"),
                MenuItem::with_action("Toggle Fullscreen", |s: &mut AppState, tx| {
                    s.clear_chrome_hover();
                    s.note_pointer_activity();
                    tx.toggle_full_screen();
                })
                .id("view-fullscreen"),
            ],
        )
        .id("menu-view"),
    ]
}
