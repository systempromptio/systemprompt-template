//! The shape every settings page has on every host, desktop and phone: a
//! header with the page's title and one line on what it holds, then cards,
//! each a raised surface holding one group's rows parted by hairlines, and
//! each row keeping its own anatomy (a fact's name and value, a choice, a
//! switch with its words).

use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::layout::edge_rule;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::SettingsSection;
use super::push::heading;
use super::strings::look;

pub(crate) const DESCRIPTION_KEY: &str = "settings-description";

pub(super) fn header(
    t: &Tokens,
    (section, l): (SettingsSection, Locale),
    size: SizeClass,
    focusable: bool,
) -> El {
    col()
        .key("settings-header")
        .w_full()
        .gap(t.layout.space.xxs)
        .child(heading(t, (section, l), size, focusable))
        .child(
            typography::meta(t, size, look::about_section(l, section))
                .key(DESCRIPTION_KEY)
                .w_full()
                .wrap(),
        )
}

pub(super) fn divided(t: &Tokens, key: &str, rows: Vec<El>) -> Vec<El> {
    let mut out = Vec::with_capacity(rows.len() * 2);
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            out.push(edge_rule(t, format!("{key}-rule-{i}")));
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
