//! The signed-out splash at Regular and Wide: the window split into the
//! brand panel on the leading side and the step on the trailing side, in a
//! narrow column whose top holds one line across every step, a little above
//! the window's middle, so a taller step grows downward and nothing above
//! it moves. The actions stack under the copy at the column's width,
//! primary first. A band across the top is the window's caption: it moves
//! the window and keeps clear of the system's caption buttons.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};

use super::view::SIGNIN_KEY;
use super::{SignInModel, brand, strings};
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
    let buttons = col()
        .key(format!("signin-actions-{id}"))
        .w_full()
        .gap(s.xs)
        .children(actions.into_iter().map(El::w_full));
    let column = col()
        .key(COLUMN_KEY)
        .w(r * COLUMN_IN_ROWS)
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
                .min_h(half + title_bar_height(t) + r * TOP_IN_ROWS),
        )
        .child(column.mt(-half));
    row()
        .key(SIGNIN_KEY)
        .role("main")
        .label(strings::FLOW)
        .w_full()
        .h_full()
        .fill(t.kit.c.bg_base)
        .child(brand::panel(t, size, model.insets.reduced_motion))
        .child(form)
        .child(caption(t, model.insets.caption_trailing))
}
