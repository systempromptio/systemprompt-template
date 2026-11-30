//! The states the Drive and Brain pages share besides their content:
//! loading drawn as placeholder rows in the content row's own box (so the
//! content lands where they stood), empty with its one action, a failed read
//! with its cause and a retry, offline with what was saved and when, a
//! refusal by policy that names its rule when the model has one, and the
//! more-to-load footer of a partial list.

use systemprompt_ui_components::button::ButtonProps;
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::feedback::{Banner, Tone};
use systemprompt_ui_components::motion;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, LiveRegion, col, el};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use crate::look;
use crate::transcript::explain;

// Why: the share of a row a placeholder name takes, about a typical name.
const NAME_SHARE: f32 = 0.45;

// Why: `n` placeholders, each in the box `frame(i)` gives: the box the
// content row it stands for is drawn in, so nothing moves on arrival.
pub(crate) fn placeholder_rows(
    t: &Tokens,
    key: &str,
    label: &str,
    n: usize,
    frame: impl Fn(usize) -> El,
) -> El {
    let rows = col()
        .key(key.to_owned())
        .role("status")
        .label(label.to_owned())
        .busy(true)
        .w_full()
        .children((0..n).map(|i| {
            frame(i).a11y_hidden().child(
                el().w_frac(NAME_SHARE)
                    .child(Skeleton::new(format!("{key}-line-{i}"), label.to_owned()).build(t)),
            )
        }));
    motion::reflow(t, rows)
}

// Why: what a state says, in one value: its key, its title, the cause (an
// empty state's body) and the way forward.
#[derive(Clone, Copy)]
pub(crate) struct StateWords<'a> {
    pub key: &'a str,
    pub title: &'a str,
    pub cause: &'a str,
    pub next: &'a str,
}

pub(crate) fn button<S: 'static>(
    t: &Tokens,
    props: ButtonProps,
    size: SizeClass,
    press: impl Fn(&mut S) + 'static,
) -> El {
    props
        .view(t, press)
        .min_h(look::control_height(t, size).max(super::row::target(t, size)))
}

pub(crate) fn empty(
    t: &Tokens,
    words: &StateWords,
    glyph: &'static Icon,
    action: Option<El>,
) -> El {
    let key = words.key;
    let mut state = EmptyState::new(format!("{key}-state"), words.title.to_owned())
        .icon(glyph)
        .description(words.cause.to_owned());
    if let Some(action) = action {
        state = state.action(action);
    }
    col()
        .key(key.to_owned())
        .w_full()
        .grow(1.0)
        .justify_center()
        .child(state.build(t))
}

pub(crate) fn failed(t: &Tokens, words: &StateWords, retry: El) -> El {
    let StateWords {
        key,
        title,
        cause,
        next,
    } = *words;
    col()
        .key(key.to_owned())
        .w_full()
        .grow(1.0)
        .justify_center()
        .live_region(LiveRegion::Assertive)
        .child(
            EmptyState::new(format!("{key}-state"), title.to_owned())
                .icon(&glyphs::CIRCLE_X)
                .description(explain(cause, next))
                .action(retry)
                .build(t),
        )
}

pub(crate) fn offline(t: &Tokens, key: &str, title: &str, words: &str) -> El {
    Banner::new(key.to_owned(), Tone::Warning, words.to_owned())
        .title(title.to_owned())
        .build(t)
        .live_region(LiveRegion::Polite)
}

// Why: a refusal is a state of the page, drawn calm: the lock, what the
// rule says, and the one way forward as the action.
pub(crate) fn denied(t: &Tokens, words: &StateWords, ask: El) -> El {
    let StateWords {
        key,
        title,
        cause,
        next,
    } = *words;
    col()
        .key(key.to_owned())
        .role("group")
        .label(title.to_owned())
        .w_full()
        .grow(1.0)
        .justify_center()
        .live_region(LiveRegion::Polite)
        .child(
            EmptyState::new(format!("{key}-state"), title.to_owned())
                .icon(&glyphs::LOCK)
                .description(explain(cause, next))
                .action(ask)
                .build(t),
        )
}

// Why: a partial list ends on the way to the rest rather than a blank edge.
pub(crate) fn more(t: &Tokens, key: &str, label: &str, action: El) -> El {
    col()
        .key(key.to_owned())
        .role("group")
        .label(label.to_owned())
        .w_full()
        .py(t.layout.space.xs)
        .items_center()
        .child(action)
}
