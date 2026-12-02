//! The palette's parts: a row with its matched characters emphasised and
//! its binding as keycaps, a group's header, the empty state and the footer
//! of key hints.

use crate::layout::hairline;
use crate::theme::Tokens;
use crate::theme::rune::{El, TextStyle, col, el, row, text};

use super::PaletteEntry;

// Why: one keycap per key of a binding written `Ctrl+K`.
const JOIN: char = '+';

// Why: The keycap chips of a binding: each key in the mono face at the small
// size, in a hairline box.
pub fn keycaps(t: &Tokens, binding: &str) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let font = TextStyle {
        size: k.ty.small.size,
        line_height: k.ty.small.line_height,
        ..k.ty.mono
    };
    row()
        .gap(s.xxs)
        .a11y_hidden()
        .children(binding.split(JOIN).map(|key| {
            el().px(s.xxs)
                .radius(k.radius.sm)
                .border(crate::layout::edge(t), k.c.border_base)
                .fill(k.c.layer_01)
                .child(text(key.to_owned()).font(font).color(k.c.text_muted))
        }))
}

// Why: The label in runs, the characters the query matched in the accent's
// text colour at the medium weight.
fn label(t: &Tokens, entry: &str, matched: &[usize], off: bool) -> El {
    let k = &t.kit;
    let mut runs: Vec<(String, bool)> = Vec::new();
    for (i, c) in entry.chars().enumerate() {
        let hit = matched.contains(&i);
        match runs.last_mut() {
            Some((run, h)) if *h == hit => run.push(c),
            _ => runs.push((c.to_string(), hit)),
        }
    }
    row()
        .grow(1.0)
        .shrink()
        .a11y_hidden()
        .children(runs.into_iter().map(|(run, hit)| {
            let (font, ink) = if off {
                (k.ty.ui, k.c.text_faint)
            } else if hit {
                (k.ty.ui_medium, k.c.text_accent)
            } else {
                (k.ty.ui, k.c.text_base)
            };
            text(run).font(font).color(ink)
        }))
}

// Why: One entry's row, the theme's dense row height (U7). The active row
// takes the accent's subtle fill and a rule of the brand orange down its
// leading edge.
pub(super) fn option(t: &Tokens, entry: &PaletteEntry, matched: &[usize], active: bool) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let mut r = row()
        .role("option")
        .label(entry.label.clone())
        .description(description(entry))
        .focus_selected(active)
        .w_full()
        .h(t.layout.row)
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .radius(k.radius.md)
        .hover(k.c.hover)
        .child(label(t, &entry.label, matched, entry.unavailable.is_some()));
    if let Some(binding) = &entry.keybind {
        r = r.child(keycaps(t, binding));
    }
    // Why: a row that cannot run here stays listed with its reason (N11)
    // and is read as disabled.
    if entry.unavailable.is_some() {
        r = r.disabled(true);
    }
    if active {
        r = r.fill(t.colors.accent_subtle).child(
            el().key("active-rule")
                .pin(Some(s.none), Some(s.xs), None, Some(s.xs))
                .w(hairline(t))
                .radius(t.layout.radius_full)
                .fill(k.c.icon_accent)
                .a11y_hidden(),
        );
    }
    r
}

// Why: what a reader hears after the label: the group, the binding and,
// for a row that cannot run here, why.
pub(super) fn description(entry: &PaletteEntry) -> String {
    let said = entry.keybind.as_ref().map_or_else(
        || entry.group.clone(),
        |bind| format!("{} \u{b7} {bind}", entry.group),
    );
    match &entry.unavailable {
        Some(why) => format!("{said} \u{b7} {why}"),
        None => said,
    }
}

// Why: A group's header: the small size in the muted ink, sitting at the
// bottom of a row-high line so it reads with the rows under it.
pub(super) fn header(t: &Tokens, group: &str) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    col()
        .w_full()
        .h(t.layout.row)
        .px(s.sm)
        .pb(s.xxs)
        .justify_end()
        .a11y_hidden()
        .child(
            text(group.to_owned())
                .font(k.ty.small_medium)
                .color(k.c.text_muted),
        )
}

// Why: The empty state: what was searched and that nothing matched it.
pub(super) fn empty(t: &Tokens, message: &str, query: &str) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    col()
        .key("palette-empty")
        .role("status")
        .label(format!("{message} \u{201c}{}\u{201d}", query.trim()))
        .w_full()
        .py(s.lg)
        .gap(s.xxs)
        .center()
        .child(
            text(message.to_owned())
                .font(k.ty.ui_medium)
                .color(k.c.text_base)
                .a11y_hidden(),
        )
        .child(
            text(query.trim().to_owned())
                .font(k.ty.small)
                .color(k.c.text_muted)
                .a11y_hidden(),
        )
}

// Why: The footer: the keys that act on the list, each a keycap and a word.
pub fn footer(t: &Tokens, hints: &[(&str, &str)]) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    row()
        .key("palette-footer")
        .w_full()
        .px(s.md)
        .py(s.xs)
        .gap(s.md)
        .border_sides([hairline(t), s.none, s.none, s.none], k.c.border_base)
        .a11y_hidden()
        .children(hints.iter().map(|(key, what)| {
            row().gap(s.xxs).center_y().child(keycaps(t, key)).child(
                text((*what).to_owned())
                    .font(k.ty.small)
                    .color(k.c.text_muted),
            )
        }))
}
