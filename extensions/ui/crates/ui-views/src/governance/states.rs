//! The states every page of these views shares besides its content:
//! loading drawn as skeleton rows at the content's own row height (so
//! nothing moves when it arrives), a read that failed with its cause and a
//! retry, offline, and a refusal by policy that names the rule, its scope
//! and the way to ask for access.

use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::feedback::{Banner, Tone};
use systemprompt_ui_components::motion;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use super::{PolicyRefusal, strings};
use crate::transcript::explain;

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
}

// Why: touch size classes take max(theme value, 44 pt): a theme's row is a
// density choice for a pointer, and a finger on a compact width needs 44 pt
// whatever the brand says.
const TOUCH: f32 = 44.0;

// Why: a row that reads as two lines (a subject over its source or age)
// is that tall, and never under a touch target.
#[must_use]
pub fn two_line_height(t: &Tokens, size: SizeClass) -> f32 {
    let k = &t.kit;
    let lines = k.ty.ui.line_height + k.ty.small.line_height + t.layout.space.xxs * 2.0;
    lines.max(touch_height(t, size))
}

#[must_use]
pub fn touch_height(t: &Tokens, size: SizeClass) -> f32 {
    if size.is_compact() {
        size.row_height(t).max(TOUCH)
    } else {
        size.row_height(t)
    }
}

// Why: `n` placeholder rows, each `height` tall: the height the content
// row they stand for takes, so the content lands where they stood.
pub fn skeleton_rows(t: &Tokens, key: &str, n: usize, height: f32) -> El {
    let s = &t.layout.space;
    // Why: the placeholders fade out under what replaces them rather than
    // leaving in one frame.
    let rows = col()
        .key(key.to_owned())
        .role("status")
        .label(strings::LOADING)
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
                .child(Skeleton::new(format!("{key}-line-{i}"), strings::LOADING).build(t))
        }));
    motion::reflow(t, rows)
}

pub fn failed(t: &Tokens, key: &str, cause: &str, retry: El) -> El {
    col()
        .key(key.to_owned())
        .w_full()
        .live_region(LiveRegion::Assertive)
        .child(
            EmptyState::new(format!("{key}-state"), strings::UNAVAILABLE)
                .icon(&glyphs::CIRCLE_X)
                .description(explain(cause, strings::NEXT_LOAD))
                .action(retry)
                .build(t),
        )
}

pub fn offline(t: &Tokens, key: &str) -> El {
    Banner::new(key.to_owned(), Tone::Warning, strings::OFFLINE)
        .title(strings::OFFLINE_TITLE)
        .build(t)
        .live_region(LiveRegion::Polite)
}

// Why: a refusal is a state of the page, drawn calm: the lock, what the rule
// says in words, where it is set, and the one way forward as the action.
pub fn refused(t: &Tokens, key: &str, refusal: &PolicyRefusal, ask: El) -> El {
    let cause = strings::denial(&refusal.rule, refusal.source);
    col()
        .key(key.to_owned())
        .role("group")
        .label(strings::REFUSED_TITLE)
        .w_full()
        .live_region(LiveRegion::Polite)
        .child(
            EmptyState::new(format!("{key}-state"), strings::REFUSED_TITLE)
                .icon(&glyphs::LOCK)
                .description(explain(
                    format!("{cause}, covering {}", refusal.scope),
                    strings::NEXT_ASK,
                ))
                .action(ask)
                .build(t),
        )
}
