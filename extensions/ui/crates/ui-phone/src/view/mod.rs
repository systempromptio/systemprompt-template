//! The phone's views: one function per screen, each drawing Compact and
//! Regular from the viewport's size class (U10). [`view`] is the root the
//! host mounts.

mod approvals;
mod chat;
mod home;
mod library;
mod nav;
mod runs;
mod shell;
mod signin;
mod states;

use chrono::{DateTime, Utc};
use systemprompt_ui_components::button::ButtonSize;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Cx, El};
use systemprompt_ui_components::theme::{Tokens, current};

pub use shell::{BACK_KEY, DRAWER_KEY, PAGE_TITLE_KEY, TOGGLE_KEY};

use crate::state::PhoneState;

/// Space the system and the keyboard take at each edge, in points.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Insets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
    /// The on-screen keyboard's height (0 when hidden).
    pub keyboard: f32,
}

impl Insets {
    /// What the foot of the page keeps clear: the keyboard when shown,
    /// otherwise the home indicator's area.
    #[must_use]
    pub fn lift(self) -> f32 {
        self.bottom.max(self.keyboard)
    }
}

/// What every screen function reads besides the state.
#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    pub t: &'a Tokens,
    pub size: SizeClass,
    pub now: DateTime<Utc>,
    pub reduced: bool,
    pub insets: Insets,
}

/// The button height for the size class: a touch target at Compact.
#[must_use]
pub const fn control(size: SizeClass) -> ButtonSize {
    if size.is_compact() {
        ButtonSize::Large
    } else {
        ButtonSize::Medium
    }
}

/// A control held to the size class's touch target: the kit sizes a
/// button's box for the desktop's dense rows, and a phone holds everything
/// pressable to the touch minimum (NF-28).
#[must_use]
pub fn touch(el: El, c: &Ctx<'_>) -> El {
    let hit = c.size.hit_target(c.t);
    el.min_h(hit).min_w(hit)
}

/// The root view: the shell around the screen on top of the route stack.
pub fn view(s: &PhoneState, cx: &mut Cx<PhoneState>) -> El {
    if s.reduced_motion {
        cx.reduced_motion(true);
    }
    let dark = s.dark.unwrap_or_else(|| cx.system_dark());
    let theme = current();
    let t = theme.tokens(dark);
    let [top, right, bottom, left] = cx.safe_area();
    let ctx = Ctx {
        t,
        size: SizeClass::from_width(s.viewport.0),
        now: s.now,
        reduced: cx.is_reduced_motion(),
        insets: Insets {
            top,
            right,
            bottom,
            left,
            keyboard: cx.keyboard_inset(),
        },
    };
    shell::frame(&ctx, s)
}
