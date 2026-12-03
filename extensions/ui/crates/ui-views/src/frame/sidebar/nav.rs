//! The sidebar's one row anatomy and state ladder, shared by New session,
//! Home, the session rows, the open sessions, Load more and the
//! destinations: one height, one leading inset, one icon size and one
//! radius; hover and pressed from the kit, the keyboard ring in the focus
//! ink, and the selection the one selection ground every nav list shares
//! (the settings list too) with the name in the base ink and the glyph in
//! the accent ink: a soft accent tint in light, a calm neutral lift in dark. A trailing mark
//! (an unread dot) sits in one fixed slot at the row's end, so the marks
//! line up down the column. Labels and empty lines are captions at the
//! titles' edge.

use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Color, El, el, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::super::{SizeClass, row_height};
use super::leaf_inset;

pub(super) fn frame(t: &Tokens, key: String, size: SizeClass) -> El {
    let s = &t.layout.space;
    row()
        .key(key)
        .w_full()
        .min_h(row_height(t, size))
        .pl(leaf_inset(t) - s.xs)
        .pr(s.xs)
        .gap(s.xs)
        .center_y()
        .radius(t.layout.control_radius)
}

// Why: the one selection mark of every nav list, the interaction selected
// role: the accent tint in light and a neutral lift in dark, never the
// accent's darkest subtle step, which reads as a maroon block on chrome.
pub(super) fn ground(t: &Tokens, root: El, selected: bool) -> El {
    if selected {
        root.fill(t.colors.interaction_selected)
    } else {
        root
    }
}

pub(super) const fn glyph_ink(t: &Tokens, selected: bool) -> Color {
    if selected {
        t.kit.c.icon_accent
    } else {
        t.kit.c.icon_muted
    }
}

pub(super) fn live(t: &Tokens, root: El) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    k.interactive(root.focusable(true))
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
}

// Why: the slot is one icon wide whether or not it holds a dot, so a dot
// on one row lines up with a dot on any other.
pub(super) fn trailing_dot(t: &Tokens, key: &str, color: Color) -> El {
    let s = &t.layout.space;
    row()
        .key(key.to_owned())
        .w(t.icons.md)
        .h(s.xs)
        .center()
        .a11y_hidden()
        .child(
            el().size(s.xs, s.xs)
                .radius(t.layout.radius_full)
                .fill(color)
                .a11y_hidden(),
        )
}

// Why: a quiet line where a list has nothing to show, set at the titles'
// edge in the caption step and the muted ink.
pub(super) fn caption_line(t: &Tokens, key: &str, words: &str, size: SizeClass) -> El {
    let s = &t.layout.space;
    text(words.to_owned())
        .key(key.to_owned())
        .role("status")
        .label(words.to_owned())
        .font(TextRole::Caption.style(t, size))
        .color(t.kit.c.text_muted)
        .w_full()
        .pt(s.xs)
        .pb(s.xs)
        .px(leaf_inset(t))
        .wrap()
}

// Why: the hairline that parts the scrolling sessions from the
// destinations, inset to the rows' edges so it never meets the column's
// own divider; at a short window the list scrolls above it and never
// draws onto the first destination.
pub(super) fn rule(t: &Tokens) -> El {
    row().key("foot-rule").w_full().px(t.layout.space.sm).child(
        el().w_full()
            .h(t.layout.hairline)
            .fill(t.kit.c.border_muted)
            .a11y_hidden(),
    )
}
