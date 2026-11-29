//! Folding the change feed into a session model: deltas join their part, a
//! repeated or older part write changes nothing, and an edit the model cannot
//! place asks for a reload once the run ends.

use systemprompt_engine::run::{EngineEvent, RunStatus};
use systemprompt_engine::store::{Change, Message, PartBody, SessionId};
use systemprompt_harness::client::screen::transcript::ModelEffect;
use systemprompt_harness_views::state::session_model::SessionModel;

use crate::transcript_client::fixtures::{assistant, loaded, text, user};

fn with_reply(id: &SessionId) -> (SessionModel, systemprompt_engine::store::Part) {
    let mut model = loaded(id);
    let prompt = user(id);
    let reply = assistant(id, &prompt.id);
    let part = text(id, &reply.id, "Hel");
    model.apply_change(&Change::MessageUpdated(Message::from(reply)));
    model.apply_change(&Change::PartUpdated(part.clone()));
    (model, part)
}

fn shown_text(model: &SessionModel) -> Vec<String> {
    model
        .messages
        .iter()
        .flat_map(|entry| &entry.parts)
        .filter_map(|part| match &part.body {
            PartBody::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn delta(id: &SessionId, part: &systemprompt_engine::store::Part, text: &str) -> Change {
    Change::PartDelta {
        session_id: id.clone(),
        message_id: part.message_id.clone(),
        part_id: part.id.clone(),
        delta: text.to_owned(),
    }
}

#[test]
fn deltas_of_one_part_join_in_the_order_they_arrive() {
    let id = SessionId::mint(&crate::IDS);
    let (mut model, part) = with_reply(&id);
    assert_eq!(
        model.apply_change(&delta(&id, &part, "lo")),
        ModelEffect::Changed
    );
    assert_eq!(
        model.apply_change(&delta(&id, &part, ", world")),
        ModelEffect::Changed
    );
    assert_eq!(
        model.apply_change(&delta(&id, &part, "")),
        ModelEffect::Unchanged
    );
    assert_eq!(shown_text(&model), ["Hello, world"]);
}

#[test]
fn writing_the_same_part_again_or_an_older_copy_changes_nothing() {
    let id = SessionId::mint(&crate::IDS);
    let (mut model, part) = with_reply(&id);
    let revision = model.revision;
    assert_eq!(
        model.apply_change(&Change::PartUpdated(part.clone())),
        ModelEffect::Unchanged
    );
    let mut older = part;
    older.updated_at -= 1;
    if let PartBody::Text { text, .. } = &mut older.body {
        text.clear();
    }
    assert_eq!(
        model.apply_change(&Change::PartUpdated(older)),
        ModelEffect::Unchanged
    );
    assert_eq!(model.revision, revision);
    assert_eq!(shown_text(&model), ["Hel"]);
}

#[test]
fn every_visible_change_raises_the_revision_and_a_change_elsewhere_does_not() {
    let id = SessionId::mint(&crate::IDS);
    let (mut model, part) = with_reply(&id);
    let before = model.revision;
    model.apply_change(&delta(&id, &part, "lo"));
    assert!(model.revision > before);
    let other = SessionId::mint(&crate::IDS);
    let after = model.revision;
    assert_eq!(
        model.apply_change(&delta(&other, &part, "!")),
        ModelEffect::Unchanged
    );
    assert_eq!(model.revision, after);
}

#[test]
fn a_part_for_a_message_the_model_has_not_seen_asks_for_a_reload() {
    let id = SessionId::mint(&crate::IDS);
    let mut model = loaded(&id);
    let prompt = user(&id);
    let reply = assistant(&id, &prompt.id);
    let orphan = text(&id, &reply.id, "lost");
    assert_eq!(
        model.apply_change(&Change::PartUpdated(orphan)),
        ModelEffect::Reload
    );
}

#[test]
fn a_delta_the_model_cannot_place_is_reloaded_once_the_run_ends() {
    let id = SessionId::mint(&crate::IDS);
    let (mut model, part) = with_reply(&id);
    let mut unknown = part.clone();
    unknown.id = text(&id, &part.message_id, "").id;
    let busy = EngineEvent::Status {
        session: id.clone(),
        status: RunStatus::Busy,
    };
    let idle = EngineEvent::Status {
        session: id.clone(),
        status: RunStatus::Idle,
    };
    assert_eq!(model.apply_event(&busy), ModelEffect::Changed);
    assert_eq!(
        model.apply_change(&delta(&id, &unknown, "x")),
        ModelEffect::Unchanged
    );
    assert!(model.stale);
    assert_eq!(model.apply_event(&idle), ModelEffect::Reload);
}
