//! The shape every settings page has on every host, desktop and phone: a
//! header with the page's title and one line on what it holds, then cards,
//! each a raised surface holding one group's rows parted by hairlines, and
//! each row keeping its own anatomy (a fact's name and value, a choice, a
//! switch with its words).

use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::layout::edge;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el};
use systemprompt_ui_components::typography;

use super::push::heading;
use super::{SettingsSection, strings};

pub const DESCRIPTION_KEY: &str = "settings-description";

pub(super) fn header(t: &Tokens, section: SettingsSection, size: SizeClass, focusable: bool) -> El {
    col()
        .key("settings-header")
        .w_full()
        .gap(t.layout.space.xxs)
        .child(heading(t, section, size, focusable))
        .child(
            typography::meta(t, size, strings::about_section(section))
                .key(DESCRIPTION_KEY)
                .w_full()
                .wrap(),
        )
}

pub(super) fn rule(t: &Tokens, key: String) -> El {
    el().key(key)
        .w_full()
        .h(edge(t))
        .fill(t.kit.c.border_muted)
        .a11y_hidden()
}

// Why: rows read as one list inside their card, so a rule at the box
// edge's weight parts each from the next and none follows the last; the
// full hairline would outweigh the card's own outline.
pub(super) fn divided(t: &Tokens, key: &str, rows: Vec<El>) -> Vec<El> {
    let mut out = Vec::with_capacity(rows.len() * 2);
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            out.push(rule(t, format!("{key}-rule-{i}")));
        }
        out.push(r);
    }
    out
}

pub(super) fn card(t: &Tokens, key: &str, title: Option<&str>, rows: Vec<El>) -> El {
    let mut card = Card::new(format!("group-{key}"));
    if let Some(title) = title {
        card = card.title(title.to_owned(), None);
    }
    card.child(
        col()
            .key(format!("group-{key}-rows"))
            .w_full()
            .children(divided(t, key, rows)),
    )
    .build(t)
}
