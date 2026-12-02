//! The one focus ring: a ring in the focus colour, as wide as the theme's
//! stroke and set off the control by the same width, so the surface colour
//! shows between them.
//!
//! Every interactive kit component draws it under focus-visible (keyboard
//! focus) and no other ring.

use crate::contrast::{self, ratio};
use crate::theme::Tokens;
use crate::theme::rune::{Color, El};

// Why: Rune draws this ring only while the keyboard put focus there
// (`:focus-visible`): a click, a focus handed over without a ring and the
// window's start draw none (native bar N2).
#[must_use]
pub fn ring(t: &Tokens, el: El) -> El {
    el.focus_ring(width(t), offset(t), color(t))
}

// Why: the ring for a control whose focus sits on an inner part (a select's
// trigger): drawn while focus is anywhere inside it, and only when the
// keyboard put it there, where rune-kit's own ring also shows for a click.
#[must_use]
pub fn ring_within(t: &Tokens, el: El) -> El {
    el.focus_visible_within_ring(width(t), offset(t), color(t))
}

// Why: the theme's stroke is the line weight it draws controls with, two
// points in the house brand, so the ring reads as the same family of line.
#[must_use]
pub const fn width(t: &Tokens) -> f32 {
    t.icons.stroke
}

#[must_use]
pub const fn offset(t: &Tokens) -> f32 {
    t.icons.stroke
}

// Why: The surfaces a focusable control sits on: the page, a card, a raised
// panel and the second layer (a selected row, a secondary button's well).
#[must_use]
pub const fn surfaces(t: &Tokens) -> [Color; 4] {
    let c = &t.kit.c;
    [c.page, c.layer_01, c.surface_raised, c.layer_02]
}

// Why: The ring's colour: the theme's focus border when it reaches the
// non-text contrast on every surface, else the accent text colour, else the
// base text colour, whichever first reaches it on the weakest pairing.
#[must_use]
pub fn color(t: &Tokens) -> Color {
    let c = &t.kit.c;
    let weakest = |ink: Color| {
        surfaces(t)
            .into_iter()
            .map(|s| ratio(ink, s))
            .fold(f32::INFINITY, f32::min)
    };
    [c.border_focus, c.text_accent, c.text_base]
        .into_iter()
        .find(|ink| weakest(*ink) >= contrast::NON_TEXT)
        .unwrap_or(c.text_base)
}
