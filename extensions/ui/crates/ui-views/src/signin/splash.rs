//! The signed-out splash at Regular and Wide: the window split into the
//! brand panel on the leading side and the step on the trailing side, in a
//! narrow column whose top holds one line across every step, a little above
//! the window's middle, so a taller step grows downward and nothing above
//! it moves. The actions sit in one row under the copy, each as wide as its
//! label: the way back at the leading end, the primary at the trailing end. A
//! band across the top is the window's caption: it moves the window and keeps
//! clear of the system's caption buttons.

use super::strings::SignInWords as W;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};

use super::view::SIGNIN_KEY;
use super::{SignInModel, brand};
use crate::frame::title_bar_height;

pub const COLUMN_KEY: &str = "signin-column";

// Why: the column's measure in tall rows: wide enough for an address and
// its error on one line each, narrow enough to read as a form, not a page.
const COLUMN_IN_ROWS: f32 = 10.5;
// Why: the column's top sits half a typical step's height above a line a
// little over the window's middle, as a native dialog's centre does,
// rather than centring each step on its own height.
const OPTICAL_CENTRE: f32 = 0.45;
const HALF_STEP_IN_ROWS: f32 = 3.0;
// Why: on a short window the column's top never rises above this margin
// under the caption band.
const TOP_IN_ROWS: f32 = 2.0;

// Why: the caption band: its empty width moves the window, and the
// trailing space the system's caption buttons are drawn over (Windows) is
// left to them, as the frame's own caption does.
fn caption(t: &Tokens, trailing: f32) -> El {
    let none = t.layout.space.none;
    let band = row()
        .key("signin-caption")
        .absolute(none, none)
        .w_full()
        .h(title_bar_height(t))
        .window_drag()
        .child(el().key("signin-caption-free").grow(1.0).h_full());
    if trailing > none {
        band.child(
            el().key("signin-caption-controls")
                .w(trailing)
                .h_full()
                .a11y_hidden(),
        )
    } else {
        band
    }
}

// Why: a native dialog's button row: the primary (first) at the trailing
// end where Return's default sits, the rest (Back, a secondary) together at
// the leading end, each as wide as its label.
fn actions_row(t: &Tokens, id: &str, actions: Vec<El>) -> El {
    let gap = t.layout.space.xs;
    let mut actions = actions.into_iter();
    let primary = actions.next();
    let leading = row()
        .key("signin-leading")
        .gap(gap)
        .center_y()
        .children(actions);
    let band = row()
        .key(format!("signin-actions-{id}"))
        .w_full()
        .gap(gap)
        .center_y()
        .justify_between()
        .child(leading);
    match primary {
        Some(primary) => band.child(primary),
        None => band,
    }
}

pub(super) fn split(
    t: &Tokens,
    model: &SignInModel<'_>,
    content: El,
    actions: Vec<El>,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    let r = t.layout.row_tall;
    let id = model.stage.id();
    let buttons = actions_row(t, id, actions);
    let column = col()
        .key(COLUMN_KEY)
        // Why: the measure is a cap, not a width: on a narrow window the
        // column shrinks with the form rather than running off its edge.
        .w_full()
        .max_w(r * COLUMN_IN_ROWS)
        .gap(s.xl)
        .child(content)
        .child(buttons);
    let half = r * HALF_STEP_IN_ROWS;
    let form = col()
        .key("signin-form")
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .h_full()
        .px(s.xxl)
        .items_center()
        .child(
            col()
                .key("signin-above")
                .w_full()
                .h_frac(OPTICAL_CENTRE)
                .min_h(r.mul_add(TOP_IN_ROWS, half + title_bar_height(t))),
        )
        .child(column.mt(-half));
    row()
        .key(SIGNIN_KEY)
        .role("main")
        .label(W::Flow.text(model.locale))
        .w_full()
        .h_full()
        .fill(t.kit.c.bg_base)
        .child(brand::panel(
            t,
            size,
            model.insets.reduced_motion,
            model.locale,
        ))
        .child(form)
        .child(caption(t, model.insets.caption_trailing))
}
