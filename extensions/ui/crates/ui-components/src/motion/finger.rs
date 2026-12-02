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

#[must_use]
pub fn nav(t: &Tokens, reduced: bool) -> Anim {
    finger(t.motion.nav, reduced)
}

#[must_use]
pub fn drawer(t: &Tokens, reduced: bool) -> Anim {
    finger(t.motion.drawer, reduced)
}

#[must_use]
pub fn sheet(t: &Tokens, reduced: bool) -> Anim {
    finger(t.motion.sheet, reduced)
}

#[must_use]
pub fn keyboard(t: &Tokens, reported: Option<(f32, u32)>, reduced: bool) -> Anim {
    if reduced {
        Anim::INSTANT
    } else {
        Anim::from(t.motion.keyboard_curve(reported))
    }
}

#[must_use]
pub fn keyboard_spring(t: &Tokens, reported: Option<(f32, u32)>, reduced: bool) -> Spring {
    if reduced {
        Spring::NONE
    } else {
        t.motion.keyboard_spring(reported)
    }
}

#[must_use]
pub fn nav_offset(shown: f32, width: f32) -> f32 {
    (1.0 - shown.clamp(0.0, 1.0)) * width
}

#[must_use]
pub fn drift_offset(t: &Tokens, shown: f32, width: f32) -> f32 {
    -t.motion.drift * width * shown.clamp(0.0, 1.0)
}

#[must_use]
pub fn dim_level(t: &Tokens, progress: f32) -> f32 {
    progress.clamp(0.0, 1.0).powf(t.motion.dim_falloff)
}

/// How far a covering page has come in and how it moves:
///
/// `shown` of the way (1 in place), across `width`, held by the finger while
/// `dragging`, and settling, entering and leaving on `settle` (`nav` or
/// `sheet`, instant under reduced motion).
#[derive(Debug, Clone, Copy)]
pub struct Cover {
    pub shown: f32,
    pub width: f32,
    pub dragging: bool,
    pub settle: Anim,
}

impl Cover {
    #[must_use]
    pub const fn curve(&self) -> Anim {
        if self.dragging {
            Anim::INSTANT
        } else {
            self.settle
        }
    }
}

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

    #[must_use]
    pub fn at(&self) -> Option<f32> {
        self.last.map(|(_, at)| at)
    }

    #[must_use]
    pub fn velocity(&self) -> f32 {
        match (self.prev, self.last) {
            (Some((t0, a0)), Some((t1, a1))) if t1 > t0 => (a1 - a0) / (t1 - t0) as f32,
            _ => 0.0,
        }
    }

    #[must_use]
    pub fn completes(&self, lookahead: f32) -> bool {
        self.at()
            .is_some_and(|at| self.velocity().mul_add(lookahead, at) > HALF)
    }
}
