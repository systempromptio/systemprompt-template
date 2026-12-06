//! The open conversation's artifacts as the snapshot names them: references,
//! with the body when the snapshot carries one, the section entered or left
//! with the conversation's context, and the transcript cards drawn for them.

use systemprompt_mobile::ConversationSnapshot;
use systemprompt_ui_sections::artifact::ArtifactBody;
use systemprompt_ui_sections::conversation::lines::Heard;
use systemprompt_ui_sections::conversation::model::ArtifactCard;
use systemprompt_ui_sections::row::RowRef;

use crate::state::PhoneState;
use crate::state::artifact::{self, ArtifactRefLine, session_body};

// Why: core's snapshot names each session artifact (id, kind, title,
// version); the phone holds them as references.
fn artifact_refs(snapshot: &ConversationSnapshot) -> Vec<ArtifactRefLine> {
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
fn place_cards(s: &PhoneState, mut entries: Vec<Heard>) -> Vec<Heard> {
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

// Why: a conversation with a context enters the section (a new chat with
// none leaves it), and the references it names now are heard at `at`, the
// transcript's length.
pub(super) fn heard(s: &mut PhoneState, snapshot: &ConversationSnapshot, at: usize) {
    match snapshot.context_id.as_ref() {
        Some(context) => artifact::enter(s, context),
        None => artifact::leave(s),
    }
    artifact::hear_refs(s, artifact_refs(snapshot), at);
    artifact::hold_bodies(s, artifact_bodies(snapshot));
}

// Why: a body the snapshot carries (capped by core) draws inline; absent or
// undecodable, the reference card stays.
fn artifact_bodies(snapshot: &ConversationSnapshot) -> Vec<(RowRef, String, u32, ArtifactBody)> {
    snapshot
        .artifacts
        .iter()
        .filter_map(|a| {
            let body = session_body::decoded(a.body_json.as_deref()?)?;
            let id = RowRef(a.artifact_id.as_str().to_owned());
            Some((id, a.title.clone(), a.version, body))
        })
        .collect()
}

// Why: whether the last line is mine is read before the cards are placed.
pub(super) fn placed(s: &PhoneState, entries: Vec<Heard>) -> (Vec<Heard>, bool) {
    let last_is_mine = matches!(entries.last(), Some(Heard::Mine { .. }));
    (place_cards(s, entries), last_is_mine)
}
