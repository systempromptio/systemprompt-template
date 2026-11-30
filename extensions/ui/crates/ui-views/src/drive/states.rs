//! The states the Drive and Brain pages share besides their content:
//! loading drawn as placeholder rows in the content row's own box (so the
//! content lands where they stood), empty with its one action, a failed read
//! as the kit's callout with its cause, the next step and a retry, offline
//! as the kit's one connection strip with what was saved and when, a refusal
//! by policy as a calm callout that names its rule when the model has one,
//! and the more-to-load footer of a partial list.

use systemprompt_ui_components::button::ButtonProps;
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::motion;
use systemprompt_ui_components::notice::{Callout, CalloutTone, ConnectionStrip};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, LiveRegion, col, el, row};

use crate::look;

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

// Why: a blocking state as the kit's callout: the title, the cause, the
// next step, and the one action under them in its touch-sized box.
fn callout(t: &Tokens, words: &StateWords, tone: CalloutTone, size: SizeClass, action: El) -> El {
    let StateWords {
        key,
        title,
        cause,
        next,
    } = *words;
    let mut block = Callout::new(format!("{key}-state"), tone, title, cause).size_class(size);
    if !next.is_empty() {
        block = block.next_step(next);
    }
    col()
        .key(key.to_owned())
        .w_full()
        .child(block.build(t).child(row().child(action)))
}

pub(crate) fn failed(t: &Tokens, words: &StateWords, size: SizeClass, retry: El) -> El {
    callout(t, words, CalloutTone::Danger, size, retry).live_region(LiveRegion::Assertive)
}

// Why: offline is the kit's one amber strip, saying what is shown and from
// when; the frame has no strip of its own yet, so the page carries it.
pub(crate) fn offline(t: &Tokens, key: &str, title: &str, saved: &str, size: SizeClass) -> El {
    col()
        .key(key.to_owned())
        .w_full()
        .live_region(LiveRegion::Polite)
        .child(
            ConnectionStrip::new(title)
                .saved(saved)
                .size_class(size)
                .build(t),
        )
}

// Why: a refusal is a state of the page, drawn calm: what the rule says
// and the one way forward as the action.
pub(crate) fn denied(t: &Tokens, words: &StateWords, size: SizeClass, ask: El) -> El {
    callout(t, words, CalloutTone::Info, size, ask)
        .role("group")
        .label(words.title.to_owned())
        .live_region(LiveRegion::Polite)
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
