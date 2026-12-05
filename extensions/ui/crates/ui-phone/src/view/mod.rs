//! The phone's views: one function per screen, each drawing Compact and
//! Regular from the viewport's size class (U10). [`view`] is the root the
//! host mounts.

mod account;
mod approvals;
mod brain;
mod chat;
mod chrome;
mod connection_strip;
mod drive;
mod governance;
mod home;
mod nav;
mod notices;
pub mod overlay;
mod page_action;
mod preferences;
pub mod remote;
mod runs;
mod scheduled;
mod shell;
mod signin;
mod stack;
mod states;
mod tokens;
pub(crate) mod words;

use chrono::{DateTime, Utc};
use systemprompt_ui_components::button::ButtonSize;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::motion;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Cx, El, ScrollPos, Spring, col};
use systemprompt_ui_components::theme::{Tokens, current};
use systemprompt_ui_sections::settings::MotionChoice;

pub use chrome::{
    BACK_KEY, CONNECTION_DOT_KEY, CONVERSATION_MENU_KEY, HEADER_RULE_KEY, MARK_ALL_READ_KEY,
    PAGE_TITLE_KEY, TOGGLE_KEY,
};
pub use overlay::Overlay;
pub use page_action::CREATE_KEY;
pub use preferences::SHEET_KEY;
pub(crate) use scheduled::words as scheduled_words;
pub use shell::DRAWER_KEY;
pub use stack::{KEYBOARD_LIFT_KEY, layer_key};

use crate::state::PhoneState;

/// Space the system and the keyboard take at each edge, in points.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Insets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
    // Why: The on-screen keyboard's height (0 when hidden).
    pub keyboard: f32,
}

impl Insets {
    // Why: What the foot of the page keeps clear: the keyboard when shown,
    // otherwise the home indicator's area.
    #[must_use]
    pub const fn lift(self) -> f32 {
        self.bottom.max(self.keyboard)
    }
}

/// What every screen function reads besides the state.
#[derive(Debug, Clone, Copy)]
pub struct Ctx<'a> {
    pub t: &'a Tokens,
    pub size: SizeClass,
    pub now: DateTime<Utc>,
    pub locale: Locale,
    pub reduced: bool,
    pub insets: Insets,
    // Why: The spring a docked bottom follows the keyboard on (none under
    // reduced motion); [`keyboard_lift`] applies it.
    pub keyboard: Spring,
    // Why: The layer over the page a screen opens its sheets, dialogs and
    // menus into; the shell mounts it under the drawer.
    pub overlay: &'a Overlay,
}

// Why: The button height for the size class: a touch target at Compact.
#[must_use]
pub const fn control(size: SizeClass) -> ButtonSize {
    if size.is_compact() {
        ButtonSize::Large
    } else {
        ButtonSize::Medium
    }
}

// Why: A control held to the size class's touch target: the kit sizes a
// button's box for the desktop's dense rows, and a phone holds everything
// pressable to the touch minimum (NF-28).
#[must_use]
pub fn touch(el: El, c: &Ctx<'_>) -> El {
    let hit = c.size.hit_target(c.t);
    el.min_h(hit).min_w(hit)
}

// Why: A docked bottom (the composer, sign-in's actions) held clear of the
// keyboard: its foot keeps [`Insets::lift`] free, and when that changes the
// dock moves with the keyboard, on the duration the host reported
// (`PhoneState::set_keyboard_motion`), rather than jumping. Under reduced
// motion it lands at once. Changes inside the dock ride the same spring, so
// its content should not wrap itself in `motion::still`.
#[must_use]
pub fn keyboard_lift(el: El, c: &Ctx<'_>) -> El {
    motion::moving(
        col()
            .key(KEYBOARD_LIFT_KEY)
            .w_full()
            .pb(c.insets.lift())
            .token_motion(c.keyboard)
            .child(el),
    )
}

// Why: A screen's scroll view that tells the header when its content is under
// it: the header then draws its hairline, and drops it back at the top.
#[must_use]
pub fn scrolled_under(scroll: El, s: &PhoneState) -> El {
    let scrolled = s.scrolled.clone();
    scroll.on_scroll_offset(move |at: ScrollPos| {
        scrolled.set(if at.offset[1] > 0.0 { 1.0 } else { 0.0 });
    })
}

// Why: The root view: the shell around the screen on top of the route stack.
// Its layout reports the surface's size to the state, so a rotation or a
// later layout reaches the size class on every host; neither host hands the
// app its surface size otherwise.
pub fn view(s: &PhoneState, cx: &mut Cx<PhoneState>) -> El {
    match s.settings.look.motion {
        MotionChoice::Reduced => cx.reduced_motion(true),
        MotionChoice::Full => cx.reduced_motion(false),
        MotionChoice::System if s.reduced_motion => cx.reduced_motion(true),
        MotionChoice::System => {},
    }
    let dark = s.dark.unwrap_or_else(|| cx.system_dark());
    let theme = current();
    let t = tokens::with_hairline(theme.tokens(dark), cx.env().scale);
    let [top, right, bottom, left] = cx.safe_area();
    let reduced = cx.is_reduced_motion();
    let overlay = Overlay::new();
    let ctx = Ctx {
        t,
        size: SizeClass::from_width(s.viewport.0),
        now: s.now,
        locale: s.locale,
        reduced,
        insets: Insets {
            top,
            right,
            bottom,
            left,
            keyboard: cx.keyboard_inset(),
        },
        keyboard: motion::keyboard_spring(t, s.keyboard_motion, reduced),
        overlay: &overlay,
    };
    shell::frame(&ctx, s).on_layout(|state: &mut PhoneState, rect: [f32; 4]| {
        let size = (rect[2], rect[3]);
        if size.0 > 0.0 && size.1 > 0.0 && state.viewport != size {
            state.set_viewport(size);
        }
    })
}
