//! The sidebar with no row to list: one muted line that says why (loading,
//! no sessions yet, nothing matches the search). New session and Clear
//! search stay where they always are: the button above and the palette.

use systemprompt_harness::client::screen::sidebar::EmptyList;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, text};
use systemprompt_ui_components::typography::TextRole;

use super::super::{SizeClass, strings};
use super::leaf_inset;

pub(super) fn empty(t: &Tokens, why: EmptyList, size: SizeClass) -> El {
    let words = strings::empty(why);
    let key = match why {
        EmptyList::Loading => "sessions-loading",
        EmptyList::NoSessions => "sessions-empty",
        EmptyList::NoMatches => "sessions-no-matches",
    };
    let line = text(words)
        .key(key)
        .role("status")
        .label(words)
        .font(TextRole::Meta.style(t, size))
        .color(t.kit.c.text_muted)
        .w_full()
        .pt(t.layout.space.sm)
        .px(leaf_inset(t) + t.layout.space.xs)
        .wrap();
    if matches!(why, EmptyList::Loading) {
        return line.busy(true);
    }
    line
}
