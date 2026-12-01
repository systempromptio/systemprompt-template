//! The only motion the kit allows (native bar, section 4 of
//! `05-native-feel.md`); every other change of state lands at once.
//!
//! | Helper | Where | Motion |
//! |---|---|---|
//! | [`pressable`] | anything pressed or hovered | none: colour changes in one frame |
//! | [`overlay`] | menu, popover, picker, dialog, palette, toast, scrim | opacity, `overlay_in` in and `overlay_out` out |
//! | [`panel`] | sidebar, details panel, drawer width or edge | the `panel` spring, no bounce |
//! | [`disclosure`] | a folding row, a folder | height on the `disclosure` spring, no bounce |
//! | [`ambient`] | the signed-out splash's and the empty session's wash, nowhere else | a slow drift, stopped while a run is in flight and under reduced motion |
//!
//! A running indicator is [`crate::indicators`]' spinner or pulse. The
//! phone's finger-driven motion (a pushed page, the drawer, a sheet, the
//! keyboard) is in [`finger`] and re-exported here.
//!
//! Stillness is structural: a window's root carries `El::instant_changes`
//! (see [`still_root`]), so nothing inside it moves, enters or leaves on
//! Rune's default fade. Only the element these helpers name re-enables
//! motion, with `El::animated_changes`, and that re-enables it for what it
//! holds too, so its content goes through [`still`] to land at once again.

mod finger;

pub use finger::{
    Cover, Flick, dim, dim_level, drawer, drift_offset, keyboard, keyboard_spring, nav, nav_offset,
    push, sheet,
};

use crate::theme::Tokens;
use crate::theme::rune::{Anim, Beat, Curve, Easing, El, LoopSpec, Sequence, Spring, Transition};

// Why: hover and press are a tone change within one frame, never a
// movement, and the element's own state changes land at once (N1, N2).
#[must_use]
pub fn pressable(_t: &Tokens, el: El) -> El {
    el.token_motion(Spring::NONE)
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .press_motion(Anim::INSTANT, Anim::INSTANT)
}

// Why: an overlay and its scrim only fade: no scale and no travel, in on
// the theme's overlay-in duration and out on the shorter overlay-out one.
// Both ease out: an exit that eased in would still be a quarter opaque on
// its last drawn frame and read as a cut.
#[must_use]
pub fn overlay(t: &Tokens, el: El) -> El {
    el.animated_changes()
        .transition(Transition::opacity())
        .transition_motion(
            Curve::tween(t.motion.overlay_in, Easing::EASE_OUT),
            Curve::tween(t.motion.overlay_out, Easing::EASE_OUT),
        )
}

// Why: the element whose width or edge moves on [`panel`]: only it moves
// inside a still window.
#[must_use]
pub fn moving(el: El) -> El {
    el.animated_changes()
}

// Why: the one curve a side panel's width or a drawer's edge moves on.
// Reduce Motion lands layout at once, so it needs no variant of its own;
// a caller that drives the value itself passes `reduced`.
#[must_use]
pub fn panel(t: &Tokens, reduced: bool) -> Anim {
    if reduced {
        Anim::INSTANT
    } else {
        Anim::from(t.motion.panel)
    }
}

// Why: the ambient wash's drift: a slow wander of a few points out and
// back, eased at every turn so it never reads as travel, over a period far
// past the pulse's so the eye cannot follow it (N13's ambient allowance).
const DRIFT: &[Beat] = &[
    Beat::new(0.0),
    Beat::new(9.0).translate(28.0, -18.0).scale(1.04),
    Beat::new(18.0).translate(-22.0, 14.0).scale(0.98),
    Beat::new(27.0),
];

// Why: the one ambient loop (native bar, section 4): a wash drifts behind
// the signed-out splash or the empty session only. It is still (no loop at
// all, not a held loop) while a run is in flight, so the run's indicator is
// the one thing moving, and under reduced motion. The wash re-enables
// motion for itself alone; it holds no content.
#[must_use]
pub fn ambient(el: El, still_now: bool) -> El {
    if still_now {
        return el;
    }
    el.animated_changes()
        .transition(Transition::none())
        .looping(LoopSpec::sequence(Sequence::new(DRIFT).repeating()))
}

// Why: content that folds and unfolds in place: its height moves on the
// disclosure spring. It never fades in on mount: the native bar allows a
// disclosure its height, not an entrance.
#[must_use]
pub fn disclosure(t: &Tokens, el: El) -> El {
    el.animated_changes()
        .token_motion(t.motion.disclosure)
        .transition(Transition::none())
}

// Why: the content of an overlay, a moving panel or a disclosure: Rune's
// `animated_changes` on the moving element re-enables motion for all it
// holds, so its content lands at once again and never fades on its own
// (the moving element's opacity or height carries the change).
#[must_use]
pub fn still(el: El) -> El {
    el.instant_changes().transition(Transition::none())
}

// Why: a window's root: every change inside lands at once (N1) unless one
// of the helpers above re-enables it. A host that builds a root outside
// the frame (a gate before the frame exists, a standalone window) calls
// this on it.
#[must_use]
pub fn still_root(el: El) -> El {
    el.instant_changes()
}
