//! The sign-in surface: the brand mark, a plain raised card and the actions
//! hold one position across every step and failure; a step's body and its
//! actions change in place, at once. The step's body has a fixed least
//! height and the actions two fixed slots, so a shorter step leaves room
//! inside the card rather than moving the primary action. At Compact the
//! card is the page, the actions follow the copy, and while the keyboard is
//! up they sit at the foot above it and the safe area.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::layout::edge;
use systemprompt_ui_components::surface::{Elevation, brand_mark, fill};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col};
use systemprompt_ui_components::typography;

use super::steps::{Step, step};
use super::{Dispatch, SignInModel, strings};
use crate::governance::touch_height;

pub const SIGNIN_KEY: &str = "signin";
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
const STEP_IN_ROWS: f32 = 8.5;
// Why: every step offers at most a primary and one other action; both slots
// are always there, so the primary sits at the same place on every step.
const ACTION_SLOTS: usize = 2;
fn heading(t: &Tokens, size: SizeClass, words: String) -> El {
    typography::section_title(t, size, words.clone())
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
    let mark = brand_mark(t, "signin-mark", t.icons.lg * MARK_SCALE);
    let typing = model.insets.keyboard > 0.0;
    let mut step_body = col()
        .w_full()
        .gap(s.md)
        .child(heading(t, size, title))
        .children(body);
    if !(size.is_compact() && typing) {
        step_body = step_body.min_h(t.layout.row_tall * STEP_IN_ROWS);
    }
    let content = step_body.key(format!("signin-step-{id}"));
    let buttons = col()
        .key(format!("signin-actions-{id}"))
        .w_full()
        .gap(s.xs)
        .children(slots::<S>(t, size, actions));
    let top = col()
        .key("signin-top")
        .w_full()
        .gap(s.lg)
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
        .fill(fill(t, Elevation::Raised))
        .radius(t.kit.radius.sm)
        .border(edge(t), t.kit.c.border_base)
        .padding(s.xl)
        .gap(s.xl)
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
        .child(card)
}
