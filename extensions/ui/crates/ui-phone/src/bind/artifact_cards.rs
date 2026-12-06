//! The open conversation's artifacts as the snapshot names them: references
//! with no body, and the transcript cards drawn for them.

use systemprompt_mobile::ConversationSnapshot;
use systemprompt_ui_sections::conversation::lines::Heard;
use systemprompt_ui_sections::conversation::model::ArtifactCard;
use systemprompt_ui_sections::row::RowRef;

use crate::state::PhoneState;
use crate::state::artifact::ArtifactRefLine;

// Why: core's snapshot names each session artifact (id, kind, title,
// version) and never its body; the phone holds them as references.
pub(super) fn artifact_refs(snapshot: &ConversationSnapshot) -> Vec<ArtifactRefLine> {
    snapshot
        .artifacts
        .iter()
        .map(|a| ArtifactRefLine {
            id: RowRef(a.artifact_id.as_str().to_owned()),
            title: a.title.clone(),
            kind: a.kind.clone(),
            version: a.version,
            kept: None,
        })
        .collect()
}

// Why: the snapshot gives an artifact no place in the transcript, so its
// card sits where the transcript ended when its reference first appeared
// (the end of the turn that was live then); one never seen sits at the end.
pub(super) fn place_cards(s: &PhoneState, mut entries: Vec<Heard>) -> Vec<Heard> {
    let end = entries.len();
    let mut cards: Vec<(usize, ArtifactCard)> = s
        .artifacts
        .refs
        .iter()
        .map(|line| {
            let placed = s.artifacts.placed.iter().find(|(id, _)| *id == line.id);
            let at = placed.map_or(end, |(_, at)| (*at).min(end));
            let card = ArtifactCard {
                id: line.id.clone(),
                title: line.title.clone(),
                kind: line.kind.clone(),
            };
            (at, card)
        })
        .collect();
    cards.sort_by_key(|(at, _)| *at);
    for (inserted, (at, card)) in cards.into_iter().enumerate() {
        entries.insert(at + inserted, Heard::Artifact(card));
    }
    entries
}
