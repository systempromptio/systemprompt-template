//! The empty session's backdrop: the product's wordmark as a large, very
//! faint watermark, and the ambient wash, two slow, wide, low-contrast
//! glows in the accent behind the page. Both are decoration, hidden from
//! readers. The wash is the one looping element on the page and holds still
//! while a run is in flight and under reduced motion.

use systemprompt_ui_components::motion;
use systemprompt_ui_components::surface::wordmark;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Color, El, el};

pub const WASH_KEY: &str = "ambient-wash";

// Why: the watermark's width in rows: wide enough to read as the page's
// mark, narrow enough to sit inside the reading column at Regular.
const WATERMARK_IN_ROWS: f32 = 12.0;
// Why: the word in the text ink and the mark in the accent, each at a
// whisper over the ground, so the watermark never competes with the field.
const WATERMARK_INK: f32 = 0.07;
const WATERMARK_MARK: f32 = 0.16;
// Why: how far the wash bleeds past the page on every side, in rows, so its
// glows fade out over the column's gutters rather than at an edge.
const WASH_BLEED_IN_ROWS: f32 = 6.0;
// Why: each glow's radius in rows, and its strength at the centre: low
// enough that text over it keeps its contrast in light and dark.
const GLOW_IN_ROWS: f32 = 14.0;
const GLOW_STRENGTH: f32 = 0.05;
// Why: an eased falloff (smoothstep at five points) instead of a straight
// ramp: the CPU renderer draws a gradient in 8-bit steps, and a linear ramp
// at this strength shows them as rings; easing spreads the steps where the
// eye looks for them least.
const FALLOFF: [(f32, f32); 5] = [(0.0, 1.0), (0.25, 0.84), (0.5, 0.5), (0.75, 0.16), (1.0, 0.0)];

#[must_use]
pub fn watermark(t: &Tokens) -> El {
    let c = &t.kit.c;
    wordmark(
        "watermark",
        t.layout.row * WATERMARK_IN_ROWS,
        c.text_base.alpha(WATERMARK_INK),
        c.icon_accent.alpha(WATERMARK_MARK),
    )
}

// Why: the aurora (S2) where the signature moments run and no run is in
// flight; the still radial wash otherwise.
#[must_use]
pub fn wash(t: &Tokens, still_now: bool) -> El {
    if !still_now
        && let Some(aurora) = systemprompt_ui_components::effects::aurora(t, WASH_KEY)
    {
        let bleed = -(t.layout.row * WASH_BLEED_IN_ROWS);
        return aurora.pin(Some(bleed), Some(bleed), Some(bleed), Some(bleed));
    }
    radial(t, still_now)
}

fn radial(t: &Tokens, still_now: bool) -> El {
    let c = &t.kit.c;
    let bleed = -(t.layout.row * WASH_BLEED_IN_ROWS);
    let radius = t.layout.row * GLOW_IN_ROWS;
    let none = t.layout.space.none;
    let glow = |color: Color| FALLOFF.map(|(at, k)| (at, color.alpha(GLOW_STRENGTH * k)));
    let second = el()
        .key("ambient-glow")
        .pin(Some(none), Some(none), Some(none), Some(none))
        .radial_gradient([0.7, 0.62], radius, glow(c.border_focus));
    let layer = el()
        .key(WASH_KEY)
        .pin(Some(bleed), Some(bleed), Some(bleed), Some(bleed))
        .radial_gradient([0.32, 0.38], radius, glow(c.bg_accent))
        .a11y_hidden()
        .child(second);
    motion::ambient(layer, still_now)
}
