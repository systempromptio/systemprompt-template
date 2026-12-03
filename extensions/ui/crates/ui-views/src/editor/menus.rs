//! The menus that follow the caret: the slash menu (every block style and
//! insert, filtered by what follows the slash) and the mention picker
//! (the people the host lists, filtered by what follows the at sign).

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::popover::Placement;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::buttons::{toggled, tool};
use super::float::float_in;
use super::keys::{mention_people, slash_items};
use super::model::{CaretMenu, EditorChrome};
use super::words::{ChromeWords as W, one};
use super::{EditorIntent, Send};
use crate::transcript::RowRef;

pub(super) const SLASH_KEY: &str = "editor-slash";
pub(super) const MENTION_KEY: &str = "editor-mention";

// Why: rows of a caret menu, the highlighted one drawn as chosen.
fn list(t: &Tokens, label: &str, rows: Vec<El>, empty: Option<El>) -> El {
    let base = col()
        .role("listbox")
        .label(label.to_owned())
        .gap(t.layout.space.xxs)
        .padding(t.layout.space.xs);
    match empty {
        Some(note) if rows.is_empty() => base.child(note),
        _ => base.children(rows),
    }
}

pub(super) fn slash<S: 'static>(
    t: &Tokens,
    c: &EditorChrome,
    size: SizeClass,
    send: Send<S>,
    layer: &mut Vec<El>,
) -> Option<El> {
    let CaretMenu { query, active, at } = c.slash.as_ref()?;
    let locale = c.locale;
    let rows = slash_items(query, locale)
        .into_iter()
        .enumerate()
        .map(|(i, item)| {
            tool(
                t,
                (
                    &format!("slash-{}", item.slug()),
                    item.word().text(locale),
                    toggled(i == *active),
                ),
                (false, size),
                (send, item.intent()),
            )
            .w_full()
        })
        .collect();
    let empty = typography::meta(t, size, one(W::SlashEmpty, locale, ("query", query)));
    let menu = list(t, W::Slash.text(locale), rows, Some(empty));
    Some(float_in(
        t,
        (SLASH_KEY, *at, Placement::BottomStart),
        menu,
        layer,
    ))
}

pub(super) fn mention<S: 'static>(
    t: &Tokens,
    c: &EditorChrome,
    size: SizeClass,
    send: Send<S>,
    layer: &mut Vec<El>,
) -> Option<El> {
    let CaretMenu { query, active, at } = c.mention.as_ref()?;
    let locale = c.locale;
    let rows = mention_people(query, &c.people)
        .into_iter()
        .enumerate()
        .map(|(i, person)| {
            tool(
                t,
                (
                    &format!("mention-{}", person.id),
                    &person.name,
                    toggled(i == *active),
                ),
                (false, size),
                (send, EditorIntent::PickPerson(RowRef(person.id.clone()))),
            )
            .w_full()
        })
        .collect();
    let empty = typography::meta(t, size, one(W::MentionEmpty, locale, ("query", query)));
    let menu = list(t, W::Mention.text(locale), rows, Some(empty));
    Some(float_in(
        t,
        (MENTION_KEY, *at, Placement::BottomStart),
        menu,
        layer,
    ))
}
