//! The folder's rows: a kind glyph, the name, one line of facts under it,
//! and the way to the row's actions; while rows are being picked, a mark on
//! the ones picked instead.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::glyphs::MORE;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, icon};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_sections::drive::model::{DriveScope, Entry};
use systemprompt_ui_sections::drive::{DriveIntent, DrivePort, DriveState};

use super::Cx;
use super::kit::{day, glyph, held, kind_words, press, size_words, tile};
use super::words::DriveWords as W;

#[must_use]
pub fn entry_key(id: &str) -> String {
    format!("drive-entry-{id}")
}

// Why: the facts under a name: what it is, when it last changed, how large
// it is, and whose it is where the list mixes owners.
// Why: a Compact row has one line for them, so it shows the two that
// tell rows apart, what it is and when it changed, and says them all.
fn facts(entry: &Entry, locale: Locale, owners: bool, brief: bool) -> String {
    let mut parts = vec![kind_words(entry.kind).text(locale).to_owned()];
    parts.extend(entry.modified.and_then(|at| day(locale, at)));
    if brief {
        return parts.join(" · ");
    }
    parts.extend(entry.size.map(size_words));
    if owners && !entry.owner.is_empty() {
        parts.push(W::OwnedBy.say(locale, &[("owner", &entry.owner)]));
    }
    parts.join(" · ")
}

fn entry_row<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    entry: &Entry,
    (size, send): Cx<P>,
) -> El {
    let l = state.locale;
    let owners = state.scope != DriveScope::Mine;
    let shown = facts(entry, l, owners, size.is_compact());
    let facts = facts(entry, l, owners, false);
    let picked = state.is_selected(&entry.id);
    let mut said = format!("{}, {facts}", entry.name);
    if picked {
        said = format!("{said}, {}", W::Picked.text(l));
    }
    let mut item = GroupedRow::new(entry_key(entry.id.as_str()), entry.name.clone())
        .subtitle(shown)
        .leading(tile(t, glyph(entry.kind)))
        .label(said)
        .on_press(press(send, DriveIntent::Open(entry.id.clone())));
    if state.is_selecting() {
        if picked {
            item = item.trailing(icon(&glyphs::CHECK, t.icons.md).color(t.kit.c.icon_accent));
        }
    } else {
        let actions = W::Actions.say(l, &[("name", &entry.name)]);
        let menu = IconButtonProps::new(format!("drive-menu-{}", entry.id), &MORE, actions)
            .kind(IconButtonKind::Ghost)
            .view(t, press(send, DriveIntent::ToggleMenu(entry.id.clone())));
        item = item.trailing(held(t, size, menu));
    }
    item.build(t)
}

pub(super) fn rows<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    shown: &[Entry],
    cx: Cx<P>,
) -> El {
    let inset = grouped::inset(t, Some(Avatar::default_side(t)));
    GroupedCard::new("drive-rows", inset)
        .rows(shown.iter().map(|entry| entry_row(t, state, entry, cx)))
        .build(t)
}
