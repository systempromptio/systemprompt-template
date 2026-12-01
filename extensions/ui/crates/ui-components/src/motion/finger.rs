//! The phone's finger-driven motion (`05-native-feel.md` section 7.1): a
//! pushed page, the drawer and a sheet follow the finger while it drags and
//! settle on their own no-bounce spring when it lets go, the page they cover
//! drifts toward the leading edge and dims, and a docked bottom rides the
//! keyboard. Under reduced motion every one of them lands at once.
//!
//! | Helper | Where | Motion |
//! |---|---|---|
//! | [`nav`], [`push`], [`nav_offset`] | a pushed page | slides in from the trailing edge on `nav` |
//! | [`drift_offset`] | the page a push or the drawer covers | drifts `drift` of the travel to the leading side |
//! | [`dim`], [`dim_level`] | the scrim over a covered page | opacity `scrim.a * progress^dim_falloff` |
//! | [`drawer`] | the drawer's edge and the page under it | the `drawer` spring |
//! | [`sheet`] | a bottom sheet | the `sheet` spring |
//! | [`keyboard`], [`keyboard_spring`] | a docked bottom (composer, sign-in actions) | the keyboard's own duration |
//! | [`Flick`] | a drag's release | position plus velocity decide the side |

use crate::theme::Tokens;
use crate::theme::rune::{Anim, Color, El, Spring, Transition, el};

// Why: a released drag past halfway, after projection, completes.
const HALF: f32 = 0.5;
// Why: a lift reported where the finger already was, sooner than this in
// seconds, is the lift itself and keeps the speed the drag had; a finger
// that rested longer had stopped, and its speed goes to zero.
const REST: f64 = 0.1;

fn finger(spring: Spring, reduced: bool) -> Anim {
    if reduced {
        Anim::INSTANT
    } else {
        Anim::from(spring)
    }
}

/// The curve a pushed page settles on when it is not under the finger.
#[must_use]
pub fn nav(t: &Tokens, reduced: bool) -> Anim {
    finger(t.motion.nav, reduced)
}

/// The curve the drawer's edge and the page under it settle on.
#[must_use]
pub fn drawer(t: &Tokens, reduced: bool) -> Anim {
    finger(t.motion.drawer, reduced)
}

/// The curve a bottom sheet settles on.
#[must_use]
pub fn sheet(t: &Tokens, reduced: bool) -> Anim {
    finger(t.motion.sheet, reduced)
}

/// The curve a docked bottom follows the keyboard on: what the host
/// reported (duration in seconds, UIKit curve), else the `keyboard` default.
#[must_use]
pub fn keyboard(t: &Tokens, reported: Option<(f32, u32)>, reduced: bool) -> Anim {
    if reduced {
        Anim::INSTANT
    } else {
        Anim::from(t.motion.keyboard_curve(reported))
    }
}

/// The spring a docked bottom's layout rides the keyboard on (see
/// `Motion::keyboard_spring`); none under reduced motion.
#[must_use]
pub fn keyboard_spring(t: &Tokens, reported: Option<(f32, u32)>, reduced: bool) -> Spring {
    if reduced {
        Spring::NONE
    } else {
        t.motion.keyboard_spring(reported)
    }
}

/// Where a pushed page that has come `shown` of the way in (1 in place, 0
/// off past the trailing edge) sits, across a page `width` wide.
#[must_use]
pub fn nav_offset(shown: f32, width: f32) -> f32 {
    (1.0 - shown.clamp(0.0, 1.0)) * width
}

/// Where the page under a cover that has come `shown` of the way in sits:
/// `drift` of the cover's travel toward the leading side.
#[must_use]
pub fn drift_offset(t: &Tokens, shown: f32, width: f32) -> f32 {
    -t.motion.drift * width * shown.clamp(0.0, 1.0)
}

/// The share of the scrim's own alpha a dim at `progress` shows (OpenCode's
/// falloff), so a dim drawn with the full scrim colour at this opacity is
/// `scrim.a * progress^dim_falloff`.
#[must_use]
pub fn dim_level(t: &Tokens, progress: f32) -> f32 {
    progress.clamp(0.0, 1.0).powf(t.motion.dim_falloff)
}

/// How far a covering page has come in and how it moves: `shown` of the
/// way (1 in place), across `width`, held by the finger while `dragging`,
/// and settling, entering and leaving on `settle` (`nav` or `sheet`,
/// instant under reduced motion).
#[derive(Debug, Clone, Copy)]
pub struct Cover {
    pub shown: f32,
    pub width: f32,
    pub dragging: bool,
    pub settle: Anim,
}

impl Cover {
    /// The curve its place and dim change on now: the finger's exactly
    /// while it drags, else `settle`.
    #[must_use]
    pub fn curve(&self) -> Anim {
        if self.dragging {
            Anim::INSTANT
        } else {
            self.settle
        }
    }
}

/// A scrim over the page `cover` covers, `scrim` at full strength faded to
/// [`dim_level`] of how far the cover is in. It fades in when it mounts and
/// out when it leaves on the cover's `settle`, and takes no input.
#[must_use]
pub fn dim(t: &Tokens, key: impl Into<String>, scrim: Color, cover: Cover) -> El {
    let s = &t.layout.space;
    let scrim = el()
        .key(key.into())
        .absolute(s.none, s.none)
        .w_full()
        .h_full()
        .fill(scrim)
        .opacity(dim_level(t, cover.shown))
        .opacity_motion(cover.curve())
        .a11y_hidden();
    super::moving(scrim)
        .transition(Transition::opacity())
        .transition_motion(cover.settle, cover.settle)
}

/// A pushed page placed by `cover`: it enters from past the trailing edge
/// and leaves back past it on the cover's `settle` (at once under reduced
/// motion), and sits at [`nav_offset`] while a drag holds it. Its content
/// goes through [`super::still`] as usual.
#[must_use]
pub fn push(t: &Tokens, page: El, cover: Cover) -> El {
    let none = t.layout.space.none;
    super::moving(page)
        .offset(nav_offset(cover.shown, cover.width), none)
        .offset_motion(cover.curve())
        .transition(Transition::offset(cover.width, none))
        .transition_motion(cover.settle, cover.settle)
}

/// A drag's last two samples, each with the window clock it came at
/// (`Tx::clock`), so a release knows the finger's speed: Rune at the pin
/// hands a drag handler its travel but not its velocity.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Flick {
    prev: Option<(f64, f32)>,
    last: Option<(f64, f32)>,
}

impl Flick {
    /// Records the drag at `at` (a fraction of its travel) at `clock`. Events
    /// in one frame share a clock, so a second one replaces the first; the
    /// same place again within a moment (the lift) is not a stop.
    pub fn sample(&mut self, clock: f64, at: f32) {
        match self.last {
            Some((when, _)) if when >= clock => self.last = Some((when, at)),
            Some((when, was)) if (at - was).abs() < f32::EPSILON && clock - when < REST => {},
            _ => {
                self.prev = self.last;
                self.last = Some((clock, at));
            },
        }
    }

    /// Where the drag was last, if it has moved.
    #[must_use]
    pub fn at(&self) -> Option<f32> {
        self.last.map(|(_, at)| at)
    }

    /// The drag's speed in fractions of its travel per second; 0 until two
    /// samples have come at different times.
    #[must_use]
    pub fn velocity(&self) -> f32 {
        match (self.prev, self.last) {
            (Some((t0, a0)), Some((t1, a1))) if t1 > t0 => (a1 - a0) / (t1 - t0) as f32,
            _ => 0.0,
        }
    }

    /// Whether a release now completes the travel: where the drag would be
    /// `lookahead` seconds on at its speed is past halfway.
    #[must_use]
    pub fn completes(&self, lookahead: f32) -> bool {
        self.at()
            .is_some_and(|at| self.velocity().mul_add(lookahead, at) > HALF)
    }
}
