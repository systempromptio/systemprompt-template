//! The short sentence the agent is told after a person's edit lands, in the
//! person's language: the artifact, its new version, and the first edits.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::edit::EditNote;
use super::words::ArtifactSay;

const SHOWN: usize = 3;

#[must_use]
pub fn tell_text(locale: Locale, title: &str, version: u32, notes: &[EditNote]) -> String {
    let n = version.to_string();
    let head = ArtifactSay::TellHead.say(locale, &[("title", title), ("n", n.as_str())]);
    let mut parts: Vec<String> = notes
        .iter()
        .take(SHOWN)
        .map(|note| line(locale, note))
        .collect();
    if notes.len() > SHOWN {
        let rest = (notes.len() - SHOWN).to_string();
        parts.push(ArtifactSay::TellMore.say(locale, &[("n", rest.as_str())]));
    }
    if parts.is_empty() {
        return format!("{head}.");
    }
    format!("{head}: {}.", parts.join("; "))
}

fn line(locale: Locale, note: &EditNote) -> String {
    match note {
        EditNote::Ticked { title } => {
            ArtifactSay::TellTicked.say(locale, &[("title", title.as_str())])
        },
        EditNote::Unticked { title } => {
            ArtifactSay::TellUnticked.say(locale, &[("title", title.as_str())])
        },
        EditNote::Renamed { from, to } => {
            ArtifactSay::TellRenamed.say(locale, &[("from", from.as_str()), ("to", to.as_str())])
        },
        EditNote::Added { title } => {
            ArtifactSay::TellAdded.say(locale, &[("title", title.as_str())])
        },
        EditNote::Removed { title } => {
            ArtifactSay::TellRemoved.say(locale, &[("title", title.as_str())])
        },
        EditNote::Cell { row, column, value } => ArtifactSay::TellCell.say(
            locale,
            &[
                ("row", row.as_str()),
                ("column", column.as_str()),
                ("value", value.as_str()),
            ],
        ),
        EditNote::RowAdded => ArtifactSay::TellRowAdded.text(locale).to_owned(),
        EditNote::RowRemoved { row } => {
            ArtifactSay::TellRowRemoved.say(locale, &[("row", row.as_str())])
        },
        EditNote::Text => ArtifactSay::TellText.text(locale).to_owned(),
        EditNote::Restored { version } => {
            let n = version.to_string();
            ArtifactSay::TellRestored.say(locale, &[("n", n.as_str())])
        },
    }
}
