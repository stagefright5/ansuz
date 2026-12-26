use rune::{
    col, el, icon, row, text, text_input, Color, Cursor, Cx, El, ScrollSpec, TextEdit, TextStyle,
    Tx,
};

use crate::icons;
use crate::palette::{
    visible_entries, PaletteEntry, PaletteKind, PALETTE_INPUT_KEY, PALETTE_LIST_KEY,
    PALETTE_ROW_HEIGHT,
};
use crate::state::AppState;
use crate::theme::VlcTokens;

/// Global deep drill-down Command Palette (`⌘⇧P`) rendered above every view and modal.
pub fn command_palette_overlay(s: &AppState, cx: &Cx<AppState>, t: &VlcTokens) -> El {
    let (win_w, win_h) = cx.window_size();
    let compact = win_w < 660.0 || win_h < 420.0;
    let top_pad = if compact { 14.0 } else { 72.0 };
    let entries = visible_entries(s);
    let selected = if entries.is_empty() {
        0
    } else {
        s.command_palette.selected.min(entries.len() - 1)
    };
    let in_subtree = !s.command_palette.path.is_empty();
    let has_query = !s.command_palette.query.text.trim().is_empty();

    let backdrop = el()
        .key("cmd-palette-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(t.chrome_scrim)
        .on_press(|s: &mut AppState| s.close_command_palette());

    // ── Breadcrumb Bar ──────────────────────────────────────────────────────
    let mut crumbs = row()
        .w_full()
        .px(14.0)
        .pt(10.0)
        .pb(6.0)
        .gap(5.0)
        .items_center()
        .justify_between();

    let mut crumb_trail = row().items_center().gap(4.0).min_w(0.0).grow(1.0);
    crumb_trail = crumb_trail.child(
        row()
            .key("cmd-palette-crumb-root")
            .role("button")
            .label("Command Palette root")
            .focusable(true)
            .h(22.0)
            .px(7.0)
            .gap(5.0)
            .items_center()
            .radius(t.r_sm)
            .fill(if !in_subtree {
                t.accent_soft
            } else {
                t.surface_elevated
            })
            .hover(t.surface_hover)
            .cursor(Cursor::Pointer)
            .on_press(|s: &mut AppState, tx: &mut Tx| s.palette_jump_to_depth(0, tx))
            .child(
                text("ᚨ")
                    .font(TextStyle::new(11.5, 700.0))
                    .color(t.accent),
            )
            .child(
                text("Ansuz")
                    .font(TextStyle::new(11.0, 600.0))
                    .color(if !in_subtree { t.accent } else { t.text_secondary }),
            ),
    );

    for (idx, &node) in s.command_palette.path.iter().enumerate() {
        let depth = idx + 1;
        let is_last = depth == s.command_palette.path.len();
        crumb_trail = crumb_trail
            .child(icon(&icons::CHEVRON_RIGHT, 11.0).color(t.text_muted))
            .child(
                el().key(format!("cmd-palette-crumb-{depth}"))
                    .role("button")
                    .label(format!("Breadcrumb {}", node.title()))
                    .focusable(true)
                    .h(22.0)
                    .px(8.0)
                    .center()
                    .radius(t.r_sm)
                    .fill(if is_last {
                        t.accent_soft
                    } else {
                        t.surface_elevated
                    })
                    .hover(t.surface_hover)
                    .cursor(Cursor::Pointer)
                    .on_press(move |s: &mut AppState, tx: &mut Tx| {
                        s.palette_jump_to_depth(depth, tx);
                    })
                    .child(
                        text(node.title())
                            .font(TextStyle::new(11.0, if is_last { 600.0 } else { 500.0 }))
                            .color(if is_last { t.accent } else { t.text_secondary }),
                    ),
            );
    }

    crumbs = crumbs.child(crumb_trail).child(
        el().px(6.0)
            .py(2.0)
            .radius(3.0)
            .fill(t.surface_elevated)
            .border(1.0, t.border_subtle)
            .child(
                text("⌘⇧P")
                    .font(TextStyle::new(10.0, 600.0))
                    .color(t.text_muted),
            ),
    );

    // ── Search Input Row ────────────────────────────────────────────────────
    let placeholder = s
        .command_palette
        .current_node()
        .map(|n| n.placeholder())
        .unwrap_or("Search settings, tracks, actions… (e.g. Audio track, Subtitle color)");

    let mut input_row = row()
        .w_full()
        .h(44.0)
        .px(14.0)
        .gap(10.0)
        .items_center()
        .border_sides([0.0, 0.0, 1.0, 0.0], t.border_subtle)
        .child(icon(&icons::SEARCH, 15.0).color(t.accent))
        .child(
            text_input(&s.command_palette.query, TextStyle::new(13.5, 400.0))
                .key(PALETTE_INPUT_KEY)
                .label("Command Palette search")
                .placeholder(placeholder, t.text_muted)
                .color(t.text)
                .autofocus()
                .grow(1.0)
                .min_w(0.0)
                .on_edit(|s: &mut AppState| &mut s.command_palette.query)
                .on_input_change(|s: &mut AppState, tx: &mut Tx| {
                    s.command_palette.selected = 0;
                    tx.scroll_to_y(PALETTE_LIST_KEY, 0.0);
                })
                .on_submit(|s: &mut AppState, tx: &mut Tx| {
                    s.activate_palette_selected(tx);
                }),
        );

    if !s.command_palette.query.text.is_empty() {
        input_row = input_row.child(
            el().key("cmd-palette-clear")
                .role("button")
                .label("Clear search")
                .focusable(true)
                .size(20.0, 20.0)
                .center()
                .radius(4.0)
                .hover(t.surface_hover)
                .cursor(Cursor::Pointer)
                .on_press(|s: &mut AppState, tx: &mut Tx| {
                    s.command_palette.query = TextEdit::new("");
                    s.command_palette.selected = 0;
                    tx.focus(PALETTE_INPUT_KEY, false);
                    tx.scroll_to_y(PALETTE_LIST_KEY, 0.0);
                })
                .child(icon(&icons::CLOSE, 11.0).color(t.text_muted)),
        );
    } else if in_subtree {
        input_row = input_row.child(
            el().key("cmd-palette-back-btn")
                .role("button")
                .label("Back one level")
                .focusable(true)
                .h(22.0)
                .px(8.0)
                .center()
                .radius(t.r_sm)
                .fill(t.surface_elevated)
                .border(1.0, t.border_subtle)
                .hover(t.surface_hover)
                .cursor(Cursor::Pointer)
                .on_press(|s: &mut AppState, tx: &mut Tx| s.palette_pop(tx))
                .child(
                    text("⌫ Back")
                        .font(TextStyle::new(10.5, 500.0))
                        .color(t.text_secondary),
                ),
        );
    }

    // ── Results List ────────────────────────────────────────────────────────
    let max_list_h = (win_h - top_pad - 134.0).clamp(110.0, 386.0);
    let content_h = if entries.is_empty() {
        86.0
    } else {
        (entries.len() as f32) * (PALETTE_ROW_HEIGHT + 2.0) + 12.0
    };
    let list_h = content_h.min(max_list_h);

    let mut list = col()
        .key(PALETTE_LIST_KEY)
        .w_full()
        .h(list_h)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .px(8.0)
        .py(6.0)
        .gap(2.0);

    if entries.is_empty() {
        list = list.child(
            col()
                .w_full()
                .py(22.0)
                .items_center()
                .gap(6.0)
                .child(
                    text(format!(
                        "No commands or settings matching \"{}\"",
                        s.command_palette.query.text.trim()
                    ))
                    .font(TextStyle::new(12.5, 500.0))
                    .color(t.text_secondary),
                )
                .child(
                    text("Try searching \"audio track\", \"subtitle color\", \"speed\", or \"theme\"")
                        .font(TextStyle::new(11.0, 400.0))
                        .color(t.text_muted),
                ),
        );
    } else {
        let current_crumb_path = s
            .command_palette
            .path
            .iter()
            .map(|n| n.title())
            .collect::<Vec<_>>()
            .join(" › ");
        for (idx, entry) in entries.iter().enumerate() {
            let is_sel = idx == selected;
            let is_direct_child_of_current =
                !current_crumb_path.is_empty() && entry.breadcrumb == current_crumb_path;
            let show_crumb = !is_direct_child_of_current && (has_query || current_crumb_path.is_empty());
            list = list.child(palette_row(entry, idx, is_sel, show_crumb, t));
        }
    }

    // ── Footer Legend ───────────────────────────────────────────────────────
    let mut hints = row().items_center().gap(10.0);
    hints = hints
        .child(footer_hint("↑↓", "Move", t))
        .child(footer_hint("↵", "Open / Apply", t));
    if in_subtree {
        hints = hints.child(footer_hint("⌫", "Back", t));
    }
    hints = hints.child(footer_hint("Esc", "Close", t));

    let count_label = if entries.len() == 1 {
        "1 match".to_string()
    } else {
        format!("{} matches", entries.len())
    };

    let footer = row()
        .w_full()
        .h(30.0)
        .px(14.0)
        .items_center()
        .justify_between()
        .fill(t.canvas)
        .border_sides([1.0, 0.0, 0.0, 0.0], t.border_subtle)
        .child(hints)
        .child(
            text(count_label)
                .font(TextStyle::new(10.5, 500.0))
                .color(t.text_muted),
        );

    let panel = col()
        .key("cmd-palette-panel")
        .role("dialog")
        .label("Command Palette")
        .modal(true, |s: &mut AppState| s.close_command_palette())
        .on_key_preview(crate::shortcuts::handle_palette_key)
        .w(620.0)
        .max_w_full()
        .max_h_full()
        .radius(t.r_lg)
        .fill(t.surface)
        .border(1.0, t.border)
        .clip_soft(0.0)
        .on_press(|_: &mut AppState| {})
        .child(crumbs)
        .child(input_row)
        .child(list)
        .child(footer);

    col()
        .key("cmd-palette-root")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .items_center()
        .pt(top_pad)
        .px(16.0)
        .pb(16.0)
        .child(backdrop)
        .child(panel)
}

fn palette_row(
    entry: &PaletteEntry,
    idx: usize,
    selected: bool,
    show_crumb: bool,
    t: &VlcTokens,
) -> El {
    let is_drill = matches!(entry.kind, PaletteKind::Drill(_));
    let mut left_content = row().items_center().gap(9.0).min_w(0.0).grow(1.0);

    // Selection accent rail
    left_content = left_content.child(
        el().w(3.0)
            .h(24.0)
            .radius(2.0)
            .fill(if selected {
                t.accent
            } else {
                Color::TRANSPARENT
            }),
    );

    // Number badge for numbered tracks / devices / queue items
    if let Some(num) = entry.index_badge {
        left_content = left_content.child(
            el().min_w(22.0)
                .h(22.0)
                .px(5.0)
                .center()
                .radius(t.r_sm)
                .fill(if entry.active || selected {
                    t.accent_soft
                } else {
                    t.surface_elevated
                })
                .border(
                    1.0,
                    if entry.active || selected {
                        t.accent
                    } else {
                        t.border_subtle
                    },
                )
                .child(
                    text(num.to_string())
                        .font(TextStyle::new(11.0, 700.0))
                        .color(if entry.active || selected {
                            t.accent
                        } else {
                            t.text_secondary
                        }),
                ),
        );
    }

    // Color swatch dot (Subtitle Colors / Accent Colors)
    if let Some(rgb) = entry.swatch_rgb {
        left_content = left_content.child(
            el().size(15.0, 15.0)
                .radius(4.0)
                .fill(Color::srgb(rgb))
                .border(1.0, t.border),
        );
    }

    // Title + optional breadcrumb tag + subtitle
    let mut title_line = row().items_center().gap(6.0).min_w(0.0).w_full();
    title_line = title_line.child(
        text(entry.title.clone())
            .font(TextStyle::new(
                12.5,
                if selected || entry.active { 600.0 } else { 500.0 },
            ))
            .color(if selected { t.text } else { t.text })
            .truncate(),
    );

    if show_crumb && !entry.breadcrumb.is_empty() && entry.breadcrumb != "Domain" {
        title_line = title_line.child(
            el().px(5.0)
                .py(1.0)
                .radius(3.0)
                .fill(t.surface_elevated)
                .child(
                    text(entry.breadcrumb.clone())
                        .font(TextStyle::new(9.5, 500.0))
                        .color(t.text_muted),
                ),
        );
    }

    let mut text_col = col().min_w(0.0).grow(1.0).gap(1.0).child(title_line);
    if !entry.subtitle.is_empty() {
        text_col = text_col.child(
            text(entry.subtitle.clone())
                .font(TextStyle::new(10.5, 400.0))
                .color(t.text_muted)
                .truncate(),
        );
    }
    left_content = left_content.child(text_col);

    // Right side metadata: current value pill, shortcut keycap, active checkmark, or drill chevron
    let mut right_meta = row().items_center().gap(6.0);
    if let Some(val) = &entry.current_value {
        right_meta = right_meta.child(
            el().px(7.0)
                .py(2.0)
                .radius(t.r_sm)
                .fill(t.surface_elevated)
                .border(1.0, t.border_subtle)
                .child(
                    text(val.clone())
                        .font(TextStyle::new(10.5, 500.0))
                        .color(t.text_secondary),
                ),
        );
    }
    if let Some(sc) = entry.shortcut {
        right_meta = right_meta.child(
            el().px(6.0)
                .py(2.0)
                .radius(3.0)
                .fill(t.surface_elevated)
                .border(1.0, t.border)
                .child(
                    text(sc)
                        .font(TextStyle::new(10.0, 600.0))
                        .color(t.accent),
                ),
        );
    }
    if entry.active {
        right_meta = right_meta.child(
            el().px(6.0)
                .py(2.0)
                .radius(t.r_sm)
                .fill(t.accent_soft)
                .child(
                    text("✓ Active")
                        .font(TextStyle::new(10.0, 600.0))
                        .color(t.accent),
                ),
        );
    }
    if is_drill {
        right_meta = right_meta.child(
            icon(&icons::CHEVRON_RIGHT, 13.0)
                .color(if selected { t.accent } else { t.text_muted }),
        );
    }

    row()
        .key(format!("cmd-palette-row-{idx}"))
        .role("button")
        .label(format!("{} {}", entry.breadcrumb, entry.title))
        .focusable(false)
        .w_full()
        .h(PALETTE_ROW_HEIGHT)
        .pr(10.0)
        .pl(4.0)
        .gap(8.0)
        .items_center()
        .justify_between()
        .radius(t.r_sm)
        .fill(if selected {
            t.accent_soft
        } else {
            Color::TRANSPARENT
        })
        .border(
            1.0,
            if selected {
                t.accent
            } else {
                Color::TRANSPARENT
            },
        )
        .hover(t.surface_hover)
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut AppState, tx: &mut Tx| {
            s.activate_palette_index(idx, tx);
        })
        .child(left_content)
        .child(right_meta)
}

fn footer_hint(key: &str, desc: &str, t: &VlcTokens) -> El {
    row()
        .items_center()
        .gap(4.0)
        .child(
            el().px(4.0)
                .py(1.0)
                .radius(3.0)
                .fill(t.surface_elevated)
                .border(1.0, t.border_subtle)
                .child(
                    text(key)
                        .font(TextStyle::new(9.5, 600.0))
                        .color(t.text_secondary),
                ),
        )
        .child(
            text(desc)
                .font(TextStyle::new(10.0, 400.0))
                .color(t.text_muted),
        )
}
