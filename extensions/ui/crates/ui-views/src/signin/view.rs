//! The sign-in surface: the brand mark, the notched surface and the actions
//! hold one position across every step and failure while each step's body
//! and its actions slide in from the trailing edge and out through the
//! leading one on the page-slide token. The step's body has a fixed least
//! height and the actions two fixed slots, so a shorter step leaves room
//! inside the surface rather than moving the primary action. The mark
//! carries [`BRAND_MATCH`], so when the flow leaves on success the sidebar
//! head's mark, carrying the same id, takes it over as one flight. At
//! Compact the surface is the page, the actions follow the copy, and while
//! the keyboard is up they sit at the foot above it and the safe area.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{Elevation, Notch, brand_mark, fill, shape};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Spring, TextEdit, Transition, col};
use systemprompt_ui_components::typography;

use super::steps::{Step, step};
use super::{Dispatch, SignInModel, strings};
use crate::governance::touch_height;

pub const SIGNIN_KEY: &str = "signin";
pub const BRAND_MATCH: &str = "brand/mark";
pub const STEP_HEADING: &str = "signin-heading";

// Why: the surface's measure in the theme's tall rows: wide enough for an
// address and its error on one line each, narrow enough to read as a card.
const CARD_WIDTH_IN_ROWS: f32 = 11.0;
// Why: the mark at twice the icon scale's large step, so it reads as the
// brand rather than as a control.
const MARK_SCALE: f32 = 2.0;
// Why: the surface hangs from a fixed line, three tall rows down, rather
// than centring: a taller step grows the surface downward and the mark
// above it never moves.
const TOP_IN_ROWS: f32 = 2.0;
// Why: the step body's least height in tall rows: the tallest step (the
// address, its error and two known instances) fits, so no step grows the
// surface or moves the actions below it.
const STEP_IN_ROWS: f32 = 10.0;
// Why: every step offers at most a primary and one other action; both slots
// are always there, so the primary sits at the same place on every step.
const ACTION_SLOTS: usize = 2;
// Why: the mark's flight is timed as a travel of four tall rows, which
// doubles the morph token's duration: long enough for the first frame not
// to outrun the handover, short enough to land well inside a second.
const FLIGHT_IN_ROWS: f32 = 4.0;

// Why: a long travel stretches its spring as the frame's panes do.
#[must_use]
pub(crate) fn long_travel(t: &Tokens, spring: Spring, travel: f32) -> Spring {
    crate::frame::over_travel(t, spring, travel)
}

// Why: a step slides a short, fixed distance (the space scale's largest
// step) and fades, rather than travelling the surface's whole width: the
// eye reads the direction, the surface stays calm, and a reversal half way
// changes speed by no more than that distance allows.
// Why: the spring every matched flight in these views takes.
#[must_use]
pub(crate) fn flight(t: &Tokens) -> Spring {
    long_travel(t, t.motion.morph, t.layout.row_tall * FLIGHT_IN_ROWS)
}

fn slide(t: &Tokens, reduced: bool) -> Transition {
    if reduced {
        return Transition::opacity();
    }
    let d = t.layout.space.xl;
    let none = t.layout.space.none;
    Transition::asymmetric(
        Transition::offset(d, none).combined(Transition::opacity()),
        Transition::offset(-d, none).combined(Transition::opacity()),
    )
}

fn sliding(t: &Tokens, key: String, el: El, reduced: bool) -> El {
    let spring = t.motion.page_slide;
    let travel = slide(t, reduced);
    el.key(key)
        .transition(travel)
        .token_motion(spring)
        .transition_motion(spring, spring)
}

fn heading(t: &Tokens, size: SizeClass, words: String) -> El {
    typography::page_title(t, size, words.clone())
        .key(STEP_HEADING)
        .role("heading")
        .label(words)
        .level(1)
        .focusable(true)
        .wrap()
        .w_full()
}

// Why: an empty slot is an unseen, disabled button, so the band of actions
// is exactly as tall whether a step has one action or two.
fn slots<S: 'static>(t: &Tokens, size: SizeClass, mut actions: Vec<El>) -> Vec<El> {
    while actions.len() < ACTION_SLOTS {
        let i = actions.len();
        actions.push(
            ButtonProps::new(format!("signin-slot-{i}"), strings::BACK)
                .kind(ButtonKind::Ghost)
                .disabled(true)
                .view(t, |_: &mut S| {})
                .min_h(touch_height(t, size))
                .w_full()
                .opacity(0.0)
                .a11y_hidden(),
        );
    }
    actions
}

pub fn sign_in<S: 'static>(
    t: &Tokens,
    model: &SignInModel<'_>,
    address: fn(&mut S) -> &mut TextEdit,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let id = model.stage.id();
    let Step {
        heading: title,
        body,
        actions,
    } = step(t, model, address, size, send);
    let mark = brand_mark(t, "signin-mark", t.icons.lg * MARK_SCALE)
        .matched(BRAND_MATCH)
        .matched_motion(flight(t));
    let typing = model.insets.keyboard > 0.0;
    let mut step_body = col()
        .w_full()
        .gap(s.md)
        .child(heading(t, size, title))
        .children(body);
    if !(size.is_compact() && typing) {
        step_body = step_body.min_h(t.layout.row_tall * STEP_IN_ROWS);
    }
    let content = sliding(
        t,
        format!("signin-step-{id}"),
        step_body,
        model.reduced_motion,
    );
    let buttons = sliding(
        t,
        format!("signin-actions-{id}"),
        col()
            .w_full()
            .gap(s.xs)
            .children(slots::<S>(t, size, actions)),
        model.reduced_motion,
    );
    let top = col()
        .key("signin-top")
        .w_full()
        .gap(s.lg)
        .clip_soft(s.none)
        .child(mark)
        .child(content);
    if size.is_compact() {
        let lift = model.insets.keyboard.max(model.insets.safe_bottom);
        let page = col()
            .key(SIGNIN_KEY)
            .role("main")
            .label(strings::FLOW)
            .w_full()
            .h_full()
            .px(s.md)
            .pt(s.xl)
            .pb(lift + s.md)
            .gap(s.xl)
            .fill(t.kit.c.layer_01)
            .child(top)
            .child(buttons);
        // Why: while typing the actions ride above the keyboard; otherwise
        // they follow the copy they act on.
        return if typing { page.justify_between() } else { page };
    }
    let card_width = t.layout.row_tall * CARD_WIDTH_IN_ROWS;
    let card = col()
        .key("signin-card")
        .w(card_width)
        .fill(fill(t, Elevation::Floating))
        .padding(s.xl)
        .gap(s.xl)
        .token_motion(long_travel(t, t.motion.reflow, card_width))
        .child(top)
        .child(buttons);
    col()
        .key(SIGNIN_KEY)
        .role("main")
        .label(strings::FLOW)
        .w_full()
        .h_full()
        .items_center()
        .pt(t.layout.row_tall * TOP_IN_ROWS)
        .child(shape(t, card, Elevation::Floating, Notch::Large))
}
