//! The kit's motion vocabulary: how a pressable answers a press, how an
//! overlay enters and leaves, and how a row reflows. Every curve is one of
//! the theme's motion tokens; under reduced motion Rune drops the travel and
//! keeps a short fade, so these helpers need no reduced variant of their own.

use crate::theme::Tokens;
use crate::theme::rune::{El, Transition, Vec2};

// Why: the theme has no press-scale or overlay-scale token yet (listed in
// the hand-off for the theme crate); these are the values Rune's kit uses
// for its own overlays and its documented press, kept in one place.
const PRESS_SCALE: f32 = 0.97;
const OVERLAY_SCALE: f32 = 0.96;

// Why: Shrinks a pressable about its centre while a press is held: down on the
// press token, back on the control token. Layout and hit testing keep the
// resting size.
#[must_use]
pub fn pressable(t: &Tokens, el: El) -> El {
    el.press_scale(PRESS_SCALE)
        .press_motion(t.motion.hover, t.motion.control)
        .hover_motion(t.motion.hover, t.motion.hover)
}

// Why: Gives an overlay its entrance and exit: a fade with a scale from
// `origin` (fractions of the overlay's own box, so the side facing its
// opener), both on the overlay token. The exit plays to completion because
// Rune keeps a removed element drawn until its exit settles.
#[must_use]
pub fn overlay(t: &Tokens, el: El, origin: Vec2) -> El {
    let spring = t.motion.overlay;
    el.transition(Transition::scale_anchor(OVERLAY_SCALE, origin))
        .token_motion(spring)
        .transition_motion(spring, spring)
}

// Why: An overlay whose widest extent is `width` enters and leaves by a
// fixed distance (the space scale's smallest step at each edge) rather than
// a ratio of its size, so a wide panel travels no further than a narrow one.
// Rune's presence exit restarts its curve from rest (rune-motion
// src/scene/phase.rs, `Event::Exit`, which runs `Act::Run { target: 0.0 }`
// on the exit anim without the entrance's velocity), so a reversal's change
// of speed is bounded by how far an edge travels; at four points it stays
// under the motion audit's point a frame.
#[must_use]
pub fn overlay_by(t: &Tokens, el: El, width: f32, origin: Vec2) -> El {
    let spring = t.motion.overlay;
    let travel = t.layout.space.xxs * 2.0;
    let scale = if width > travel {
        1.0 - travel / width
    } else {
        1.0
    };
    el.transition(Transition::scale_anchor(scale, origin))
        .token_motion(spring)
        .transition_motion(spring, spring)
}

// Why: the scrim under a modal overlay blurs the page behind it. Under
// reduced transparency Rune skips the blur and the scrim's own translucent
// fill stays, so the page still reads as set back. The theme has no blur
// token; the space scale's small step stands in (listed in the hand-off).
#[must_use]
pub fn frost(t: &Tokens, scrim: El) -> El {
    scrim.backdrop_blur(t.layout.space.sm)
}

// Why: A full-window layer under an overlay (a scrim): it fades in and out on
// the overlay token and never travels.
#[must_use]
pub fn backdrop(t: &Tokens, el: El) -> El {
    let spring = t.motion.overlay;
    el.transition(Transition::opacity())
        .token_motion(spring)
        .transition_motion(spring, spring)
}

// Why: A row that can be inserted into or removed from a list: it fades in and
// out, and it and the rows around it move to their new places on the
// reflow token instead of jumping.
#[must_use]
pub fn reflow(t: &Tokens, el: El) -> El {
    let spring = t.motion.reflow;
    el.transition(Transition::opacity())
        .token_motion(spring)
        .transition_motion(spring, spring)
}

// Why: Content that folds and unfolds in place (a diff's collapsed region, a
// code block switching to wrapped lines): its layout springs on the
// disclosure token.
#[must_use]
pub fn disclosure(t: &Tokens, el: El) -> El {
    el.token_motion(t.motion.disclosure)
}

// Why: The centre of a box, for an overlay that opens from no particular side
// (a centred dialog).
#[must_use]
pub const fn centre() -> Vec2 {
    Vec2::new(0.5, 0.5)
}
