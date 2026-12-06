//! The kit's motion: Fluent's vocabulary (native bar, section 4 of
//! `05-native-feel.md`); every change of state not named here lands at once.
//!
//! | Helper | Where | Motion |
//! |---|---|---|
//! | [`pressable`] | anything pressed or hovered | colour over `fast`; press a deeper tone; no scale |
//! | [`overlay`] | a scrim | fade, `normal` in and `fast` out |
//! | [`flyout`] | menu, popover, tooltip, palette, toast | 8 pt rise plus fade, `normal` decelerate in, `fast` accelerate out |
//! | [`dialog`] | the model picker, the permission request | fade plus scale from 0.98, `slow` in, `fast` out |
//! | [`panel`] | sidebar, details panel, drawer, a tab's width | the `layout` spring, no bounce |
//! | [`disclosure`] | a folding row, a folder | height on the `layout` spring |
//! | [`entrance`] | a new message | 4 pt rise plus fade, `normal`, once |
//! | [`staggered`] | a list's rows on its first showing | [`entrance`] 20 ms apart, at most 8 |
//! | [`connected`] | a session's title: Home row, tab, header | a matched flight on `slow` |
//! | [`connected_instance`] | the chosen instance: its row on the gate, the next step's head | a matched flight on `slow`, once |
//! | [`connected_mark`] | the brand mark: the launch page, then the page it opens | a matched flight on `slow`, once |
//! | [`step_swap`] | a sign-in step's body and actions | a cross-fade in place on `fast` |
//! | [`ambient`] | the signed-out splash's and the empty session's wash | a slow drift, stopped while a run is in flight and under reduced motion |
//!
//! A running indicator is [`crate::indicators`]' shimmer or spinner. The
//! phone's finger-driven motion (a pushed page, the drawer, a sheet, the
//! keyboard) is in `finger` and re-exported here.
//!
//! Motion is structural: a window's root carries `El::instant_changes`
//! (see [`still_root`]), so nothing inside it moves, enters or leaves on
//! Rune's default fade. Only the element these helpers name re-enables
//! motion, with `El::animated_changes`, and that re-enables it for what it
//! holds too, so its content goes through [`still`] to land at once again.
//! Under reduced motion (the host sets it each frame in the environment) each
//! of them lands what it holds at once, as [`still`] does.

mod finger;

pub use finger::{
    Cover, Flick, dim, dim_level, drawer, drift_offset, keyboard, keyboard_spring, nav, nav_offset,
    push, sheet,
};

use crate::theme::Tokens;
use crate::theme::rune::{
    Anim, Beat, Blend, Curve, Easing, El, LoopSpec, Sequence, Spring, Transition, row,
};

fn enter(t: &Tokens, seconds: f32) -> Anim {
    Anim::from(Curve::tween(seconds, t.motion.decelerate))
}

// Why: Rune draws its last frame of a fade before the token ends, so the
// accelerate curve and linear leave it visibly opaque (a cut) and Fluent's
// decelerate clears it too early; the cubic ease-out stays in sight for the
// token and is nearly clear on that frame. An exit merges from where an
// interrupted entrance got to, so it runs the whole token.
const EASE_OUT_CUBIC: Easing = Easing::cubic(0.33, 1.0, 0.68, 1.0);

fn leave(t: &Tokens) -> Anim {
    Anim {
        blend: Blend::Merge,
        ..Anim::from(Curve::tween(t.motion.fast, EASE_OUT_CUBIC))
    }
}

// Why: hover and press are a colour change over Fluent's `fast`, never a
// movement or a scale, and the element's own state changes land at once
// (N1, N2).
#[must_use]
pub fn pressable(t: &Tokens, el: El) -> El {
    let tone = enter(t, t.motion.fast);
    el.token_motion(Spring::NONE)
        .hover_motion(tone, tone)
        .press_motion(Anim::INSTANT, Anim::INSTANT)
}

// Why: a scrim only fades: in on `normal`, out on `fast`.
#[must_use]
pub fn overlay(t: &Tokens, el: El) -> El {
    if reduced() {
        return still(el);
    }
    el.animated_changes()
        .transition(Transition::opacity())
        .transition_motion(enter(t, t.motion.normal), leave(t))
}

// Why: Fluent's flyout: it rises 8 pt as it fades in on `normal`
// (decelerate) and fades out on `fast` (accelerate), with no overshoot and
// no travel on the way out.
#[must_use]
pub fn flyout(t: &Tokens, el: El) -> El {
    if reduced() {
        return still(el);
    }
    let rise = Transition::offset(0.0, t.motion.flyout_rise).combined(Transition::opacity());
    el.animated_changes()
        .transition(Transition::asymmetric(rise, Transition::opacity()))
        .transition_motion(enter(t, t.motion.normal), leave(t))
}

// Why: Fluent's dialog: it fades in from 0.98 of its size on `slow` and
// fades out on `fast`.
#[must_use]
pub fn dialog(t: &Tokens, el: El) -> El {
    if reduced() {
        return still(el);
    }
    let grow = Transition::scale(t.motion.dialog_from).combined(Transition::opacity());
    el.animated_changes()
        .transition(Transition::asymmetric(grow, Transition::opacity()))
        .transition_motion(enter(t, t.motion.slow), leave(t))
}

// Why: a new message (the person's, or a reply's first token) rises 4 pt
// as it fades in, once; what streams into it afterwards does not move.
#[must_use]
pub fn entrance(t: &Tokens, el: El) -> El {
    if reduced() {
        return still(el);
    }
    let rise = Transition::offset(0.0, t.motion.message_rise).combined(Transition::opacity());
    el.animated_changes()
        .transition(Transition::asymmetric(rise, Transition::none()))
        .transition_motion(enter(t, t.motion.normal), Anim::INSTANT)
}

// Why: an entrance held back until `after` seconds into a timed sequence
// whose moments the caller keeps as data (the mark's build), so its delay
// stays inside the kit's motion helpers.
#[must_use]
pub fn entering_after(el: El, after: f32) -> El {
    el.enter_delay(after)
}

// Why: a list's rows on its first showing: each enters as a message does,
// `stagger_step` after the one before, and rows past `stagger_max` with
// the last of them, so a long list never trails. The caller keys the rows
// so a later frame keeps them mounted and nothing enters again.
#[must_use]
pub fn staggered(t: &Tokens, el: El, index: usize) -> El {
    if reduced() {
        return still(el);
    }
    let step = index.min(t.motion.stagger_max.saturating_sub(1));
    #[expect(clippy::cast_precision_loss, reason = "at most stagger_max, a handful")]
    let delay = step as f32 * t.motion.stagger_step;
    entrance(t, el).enter_delay(delay)
}

// Why: Fluent's connected animation: the title that names a session flies
// from its Home row to the session's header on `slow` when the session
// opens. `id` is the session's id, the same on both ends; `place` tells
// the two apart (`row`, `header`). The title is wrapped, so it keeps its
// own key, and the wrapper is keyed `session:<place>:<id>` for the tour.
// Only one element per id is ever on screen, so the flight has one source
// and one target (the tab's title stays where it is).
#[must_use]
pub fn connected(t: &Tokens, el: El, place: &str, id: &str) -> El {
    matched(t, el, CONNECTED, place, id)
}

fn matched(t: &Tokens, el: El, prefix: &str, place: &str, id: &str) -> El {
    row()
        .key(format!("{prefix}{place}:{id}"))
        .matched(format!("{prefix}{id}"))
        .matched_motion(enter(t, t.motion.slow))
        .shrink()
        .min_w(t.layout.space.none)
        .center_y()
        .child(el)
}

pub const CONNECTED: &str = "session:";

pub const INSTANCE: &str = "instance:";

// Why: the gate's connected animation (section 4.1): the instance a person
// chose flies from its row to the head of the step that follows, on
// `slow`, once. `id` is the instance's host, the same on both ends, and
// `place` tells the two apart (`row`, `head`).
#[must_use]
pub fn connected_instance(t: &Tokens, el: El, place: &str, id: &str) -> El {
    matched(t, el, INSTANCE, place, id)
}

pub const MARK: &str = "mark:";

// Why: the launch's connected animation: the brand mark a phone opens on
// flies to its place on the page that follows, on `slow`, once. `place`
// tells the two ends apart (`launch`, `home`); only one is ever on screen.
#[must_use]
pub fn connected_mark(t: &Tokens, el: El, place: &str) -> El {
    matched(t, el, MARK, place, "brand")
}

// Why: a sign-in step replaces the one before it in place (section 4.1):
// the keyed step fades in on `fast` as the old one fades out, with no
// travel and no scale. The caller keys `el` by the step and passes its
// content through [`still`], so nothing inside fades on its own.
#[must_use]
pub fn step_swap(t: &Tokens, el: El) -> El {
    if reduced() {
        return still(el);
    }
    el.animated_changes()
        .transition(Transition::opacity())
        .transition_motion(enter(t, t.motion.fast), leave(t))
}

// Why: the element whose width or edge moves on [`panel`]: only it moves
// inside a still window.
#[must_use]
pub fn moving(el: El) -> El {
    el.animated_changes()
}

// Why: the one curve a side panel's width, a drawer's edge or a tab's
// width moves on: the critically damped layout spring. Reduce Motion lands
// layout at once, so it needs no variant of its own; a caller that drives
// the value itself passes `reduced`.
#[must_use]
pub fn panel(t: &Tokens, reduced: bool) -> Anim {
    if reduced {
        Anim::INSTANT
    } else {
        Anim::from(t.motion.layout)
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
// layout spring. It never fades in on mount: the native bar allows a
// disclosure its height, not an entrance.
#[must_use]
pub fn disclosure(t: &Tokens, el: El) -> El {
    if reduced() {
        return still(el);
    }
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

fn reduced() -> bool {
    crate::environment::get().reduced_motion
}
