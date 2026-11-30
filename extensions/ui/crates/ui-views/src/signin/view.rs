//! The sign-in surface: the brand mark over a plain card sized to its
//! content, its centre line slightly above the window's middle. The mark
//! and the card's top hold one line across every step;
//! a step's body and its actions change in place, at once, and the card
//! grows or shrinks below them. At Regular the actions are label-wide and
//! sit at the trailing edge, primary first, as a native dialog's do. At
//! Compact the card is the page, the actions span it as touch targets and
//! follow the copy, and while the keyboard is up they sit at the foot
//! above it and the safe area.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{Elevation, brand_mark, fill};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::steps::{Step, step};
use super::{Dispatch, SignInModel, strings};

pub const SIGNIN_KEY: &str = "signin";
pub const STEP_HEADING: &str = "signin-heading";

// Why: the surface's measure in the theme's tall rows: wide enough for an
// address and its error on one line each, narrow enough to read as a
// dialog rather than a page.
const CARD_WIDTH_IN_ROWS: f32 = 9.5;
// Why: the mark at twice the icon scale's large step, so it reads as the
// brand rather than as a control.
const MARK_SCALE: f32 = 2.0;
// Why: the card's centre line sits slightly above the window's middle, as
// a native dialog's does. It is anchored at half a typical card's height
// above that line rather than centred on each step's own height, so a
// taller step grows the card downward and the mark never moves.
const OPTICAL_CENTRE: f32 = 0.45;
const HALF_CARD_IN_ROWS: f32 = 3.0;
// Why: on a short window the card's top never rises above this margin.
const TOP_IN_ROWS: f32 = 2.0;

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
    let content = col()
        .key(format!("signin-step-{id}"))
        .w_full()
        .gap(s.md)
        .child(heading(t, size, title))
        .children(body);
    let top = col()
        .key("signin-top")
        .w_full()
        .gap(s.lg)
        .child(mark)
        .child(content);
    if size.is_compact() {
        let buttons = col()
            .key(format!("signin-actions-{id}"))
            .w_full()
            .gap(s.xs)
            .children(actions);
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
    let buttons = row()
        .key(format!("signin-actions-{id}"))
        .w_full()
        .justify_end()
        .center_y()
        .flex_wrap()
        .gap(s.sm)
        .children(actions);
    let half = t.layout.row_tall * HALF_CARD_IN_ROWS;
    let card = col()
        .key("signin-card")
        .w(t.layout.row_tall * CARD_WIDTH_IN_ROWS)
        .fill(fill(t, Elevation::Raised))
        .radius(t.kit.radius.sm)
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
        .child(
            col()
                .key("signin-above")
                .w_full()
                .h_frac(OPTICAL_CENTRE)
                .min_h(half + t.layout.row_tall * TOP_IN_ROWS),
        )
        .child(card.mt(-half))
}
