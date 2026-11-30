//! The sign-in surface: the brand mark and the notched surface hold still
//! while each step's body and its actions slide in from the trailing edge
//! and out through the leading one on the overlay token (the theme has no
//! page-slide token yet). The mark carries [`BRAND_MATCH`], so when the
//! flow leaves on success the sidebar head's mark, carrying the same id,
//! takes it over as one flight. At Compact the surface is the page and its
//! actions sit at the foot above the keyboard and the safe area.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{Elevation, Notch, brand_mark, fill, shape};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Spring, TextEdit, Transition, col, text};

use super::steps::{Step, step};
use super::{Dispatch, SignInModel, strings};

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
const TOP_IN_ROWS: f32 = 3.0;
// Why: the mark's flight is timed as a travel of four tall rows, which
// doubles the morph token's duration: long enough for the first frame not
// to outrun the handover, short enough to land well inside a second.
const FLIGHT_IN_ROWS: f32 = 4.0;

// Why: a theme spring is timed for a control's travel, the theme's tall
// row; over a longer travel the same spring starts from rest so hard that
// its second frame outruns the first. As the frame's pane motion does, the
// duration grows with the square root of the travel over that reference.
#[must_use]
pub(crate) fn long_travel(t: &Tokens, spring: Spring, travel: f32) -> Spring {
    let reference = t.layout.row_tall.max(1.0);
    let scale = (travel / reference).max(1.0).sqrt();
    spring.with_duration(spring.duration * scale)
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
    let spring = t.motion.overlay;
    let travel = slide(t, reduced);
    el.key(key)
        .transition(travel)
        .token_motion(spring)
        .transition_motion(spring, spring)
}

fn heading(t: &Tokens, words: String) -> El {
    text(words.clone())
        .key(STEP_HEADING)
        .role("heading")
        .label(words.clone())
        .level(1)
        .focusable(true)
        .font(t.headings.heading)
        .color(t.kit.c.text_base)
        .wrap()
        .w_full()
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
    let content = sliding(
        t,
        format!("signin-step-{id}"),
        col()
            .w_full()
            .gap(s.md)
            .child(heading(t, title))
            .children(body),
        model.reduced_motion,
    );
    let buttons = sliding(
        t,
        format!("signin-actions-{id}"),
        col().w_full().gap(s.xs).children(actions),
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
        return col()
            .key(SIGNIN_KEY)
            .role("main")
            .label(strings::FLOW)
            .w_full()
            .h_full()
            .px(s.md)
            .pt(s.xl)
            .pb(lift + s.md)
            .justify_between()
            .fill(t.kit.c.layer_01)
            .child(top)
            .child(buttons);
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
