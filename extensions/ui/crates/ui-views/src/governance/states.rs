//! The states every page of these views shares besides its content:
//! loading drawn as skeleton rows at the content's own row height (so
//! nothing moves when it arrives), an empty list or an unadmitted
//! destination as one muted line, a read that failed and a refusal by
//! policy. Both failures are the kit's callout: a title, the cause, the next
//! step and one action. Offline is not drawn here: the frame's one
//! connection strip says it, and the page shows what was last synced. A
//! stale page is its content under one quiet line saying when it was last
//! fresh and why the refresh after failed.

use systemprompt_ui_components::button::ButtonSize;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Color, El, LiveRegion, col, row};
use systemprompt_ui_components::typography::{self, TextRole};

use systemprompt_models::session::time::Ago;

use super::PolicyRefusal;
use super::strings::{self, GovernanceWords as W};

/// Where a page's read stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PageLoad {
    #[default]
    Loading,
    Ready,
    Failed {
        cause: String,
    },
    Offline,
    Refused(PolicyRefusal),
    Empty,
    // Why: The content of the read `since` ago, kept after a later one failed
    // for `cause`.
    Stale {
        since: Ago,
        cause: String,
    },
}

// Why: touch size classes take max(theme value, 44 pt): a theme's row is a
// density choice for a pointer, and a finger on a compact width needs 44 pt
// whatever the brand says.
const TOUCH: f32 = 44.0;

// Why: a row that reads as two lines (a subject over its source or age)
// is that tall, and never under a touch target.
#[must_use]
pub fn two_line_height(t: &Tokens, size: SizeClass) -> f32 {
    let body = TextRole::Body.style(t, size).line_height;
    let meta = TextRole::Meta.style(t, size).line_height;
    let lines = t.layout.space.xxs.mul_add(2.0, body + meta);
    lines.max(touch_height(t, size))
}

// Why: an icon button in a row keeps the row at the desktop's density
// (the small control) and grows to the touch target on a phone.
#[must_use]
pub const fn icon_size(size: SizeClass) -> ButtonSize {
    if size.is_compact() {
        ButtonSize::Medium
    } else {
        ButtonSize::Small
    }
}

#[must_use]
pub const fn icon_hit(t: &Tokens, size: SizeClass) -> f32 {
    if size.is_compact() {
        touch_height(t, size)
    } else {
        t.layout.space.none
    }
}

#[must_use]
pub const fn touch_height(t: &Tokens, size: SizeClass) -> f32 {
    if size.is_compact() {
        size.row_height(t).max(TOUCH)
    } else {
        size.row_height(t)
    }
}

// Why: `n` placeholder rows, each `height` tall: the height the content
// row they stand for takes, so the content lands where they stood. `over`
// is the surface they sit on, so the bars stand off it in light and dark.
pub fn skeleton_rows(t: &Tokens, key: &str, n: usize, height: f32, over: Color) -> El {
    skeleton_rows_in(t, key, (n, height), over, Locale::En)
}

pub fn skeleton_rows_in(
    t: &Tokens,
    key: &str,
    (n, height): (usize, f32),
    over: Color,
    locale: Locale,
) -> El {
    let s = &t.layout.space;
    let loading = strings::word(locale, W::Loading);
    col()
        .key(key.to_owned())
        .role("status")
        .label(loading)
        .busy(true)
        .w_full()
        .children((0..n).map(|i| {
            row()
                .key(format!("{key}-row-{i}"))
                .w_full()
                .min_h(height)
                .px(s.sm)
                .center_y()
                .a11y_hidden()
                .child(
                    Skeleton::new(format!("{key}-line-{i}"), loading)
                        .over(over)
                        .build(t),
                )
        }))
}

// Why: an empty list, and a destination the instance does not admit, is
// one muted line where the content would start: no icon, no heading, no
// action.
#[must_use]
pub fn muted_line(t: &Tokens, key: &str, words: &str, size: SizeClass) -> El {
    typography::meta(t, size, words)
        .key(key.to_owned())
        .role("status")
        .label(words.to_owned())
        .wrap()
        .w_full()
        .py(t.layout.space.xs)
}

// Why: a stale page keeps its content; this one line over it says when it
// was last fresh and why the refresh after failed, in the muted tone of an
// empty line, so it informs without alarming.
#[must_use]
pub fn stale_line(t: &Tokens, key: &str, since: Ago, cause: &str, size: SizeClass) -> El {
    stale_line_in(t, key, (since, cause), size, Locale::En)
}

#[must_use]
pub fn stale_line_in(
    t: &Tokens,
    key: &str,
    (since, cause): (Ago, &str),
    size: SizeClass,
    locale: Locale,
) -> El {
    muted_line(t, key, &strings::stale(locale, since, cause), size)
}

// Why: the callout's own action is a press with no key of its own; the
// views' actions carry keys the host and the tests address, so the action
// is appended as the callout's one control.
fn with_action(callout: El, action: El) -> El {
    callout.child(row().key("callout-action").child(action))
}

/// A read that failed: the callout's key, its title and the cause.
#[derive(Debug)]
pub struct Failure<'a> {
    pub key: &'a str,
    pub title: &'a str,
    pub cause: &'a str,
}

pub fn failed(t: &Tokens, failure: &Failure<'_>, size: SizeClass, retry: El) -> El {
    failed_in(t, failure, size, retry, Locale::En)
}

pub fn failed_in(
    t: &Tokens,
    failure: &Failure<'_>,
    size: SizeClass,
    retry: El,
    locale: Locale,
) -> El {
    let Failure { key, title, cause } = *failure;
    let callout = Callout::new(key.to_owned(), CalloutTone::Warning, title, cause)
        .next_step(strings::word(locale, W::NextLoad))
        .size_class(size)
        .build(t)
        .live_region(LiveRegion::Assertive);
    with_action(callout, retry)
}

// Why: a refusal is a state of the page, drawn calm in the info tone: what
// the rule blocks in words, the scope it covers and the one way forward.
pub fn refused(t: &Tokens, key: &str, refusal: &PolicyRefusal, size: SizeClass, ask: El) -> El {
    refused_in(t, (key, refusal), size, ask, Locale::En)
}

pub fn refused_in(
    t: &Tokens,
    (key, refusal): (&str, &PolicyRefusal),
    size: SizeClass,
    ask: El,
    locale: Locale,
) -> El {
    let cause = format!(
        "{} {}",
        strings::denial(locale, &refusal.rule, refusal.source),
        strings::covering(locale, &refusal.scope)
    );
    let callout = Callout::new(
        key.to_owned(),
        CalloutTone::Info,
        strings::word(locale, W::RefusedTitle),
        cause,
    )
    .next_step(strings::word(locale, W::NextAsk))
    .size_class(size)
    .build(t)
    .live_region(LiveRegion::Polite);
    with_action(callout, ask)
}
