//! The session model under a live turn: text that streams and settles, a
//! reply that failed, a retry in waiting, and an undo with its way back.

use systemprompt_engine::run::{EngineEvent, RunStatus};
use systemprompt_engine::store::{
    Change, FinishReason, MessageError, MessageErrorKind, PartBody, RevertMarker, SessionId,
};
use systemprompt_harness::client::screen::session_header::{HeaderState, RunPhase};
use systemprompt_harness::client::screen::transcript::ModelEffect;
use systemprompt_harness_views::state::session_model::SessionModel;
use systemprompt_harness_views::transcript::rows::{changed_range, row_keys};

use super::fixtures::{assistant, entry, loaded, reasoning, text, user};
use crate::TestResult;

fn status(model: &mut SessionModel, id: &SessionId, status: RunStatus) -> ModelEffect {
    model.apply_event(&EngineEvent::Status {
        session: id.clone(),
        status,
    })
}

#[test]
fn streamed_text_grows_in_place_and_the_final_text_replaces_it() {
    let id = SessionId::mint(&crate::IDS);
    let mut model = loaded(&id);
    let prompt = user(&id);
    let reply = assistant(&id, &prompt.id);
    let asked = text(&id, &prompt.id, "Summarize the plan");
    let thought = reasoning(&id, &reply.id, "Thinking it over");
    let answer = text(&id, &reply.id, "");
    for change in [
        Change::MessageUpdated(prompt.into()),
        Change::PartUpdated(asked),
        Change::MessageUpdated(reply.clone().into()),
        Change::PartUpdated(thought),
        Change::PartUpdated(answer.clone()),
    ] {
        assert_eq!(model.apply_change(&change), ModelEffect::Changed);
    }
    assert_eq!(
        status(&mut model, &id, RunStatus::Busy),
        ModelEffect::Changed
    );

    for delta in ["The plan has ", "two steps."] {
        let grown = model.apply_change(&Change::PartDelta {
            session_id: id.clone(),
            message_id: reply.id.clone(),
            part_id: answer.id.clone(),
            delta: delta.to_owned(),
        });
        assert_eq!(grown, ModelEffect::Changed);
    }
    let streamed = row_keys(
        &model.messages,
        RunPhase::from(&model.status) != RunPhase::Idle,
    );
    assert_eq!(streamed.len(), 2);
    assert_eq!(
        model.messages[1].parts[1].body.text(),
        Some("The plan has two steps.")
    );

    let mut settled = answer.clone();
    settled.updated_at = answer.updated_at + 1;
    settled.body = PartBody::Text {
        text: "The plan has three steps.".to_owned(),
        synthetic: false,
    };
    assert_eq!(
        model.apply_change(&Change::PartUpdated(settled)),
        ModelEffect::Changed
    );
    assert_eq!(model.messages[1].parts.len(), 2);
    assert_eq!(
        model.messages[1].parts[1].body.text(),
        Some("The plan has three steps.")
    );

    let mut finished = reply;
    finished.finish = Some(FinishReason::Stop);
    finished.completed_at = Some(finished.created_at + 9_000);
    assert_eq!(
        model.apply_change(&Change::MessageUpdated(finished.into())),
        ModelEffect::Changed
    );
    assert_eq!(
        status(&mut model, &id, RunStatus::Idle),
        ModelEffect::Changed
    );
    let ended = row_keys(
        &model.messages,
        RunPhase::from(&model.status) != RunPhase::Idle,
    );
    assert_eq!(changed_range(&streamed, &ended), Some((1..2, 1)));
}

#[test]
fn a_failed_reply_without_content_keeps_its_row_and_a_retry_is_held_with_its_attempt() {
    let id = SessionId::mint(&crate::IDS);
    let prompt = user(&id);
    let silent = assistant(&id, &prompt.id);
    let mut broken = assistant(&id, &prompt.id);
    broken.error = Some(MessageError {
        kind: MessageErrorKind::Api,
        message: "bad request".to_owned(),
        status: Some(400),
        retryable: false,
    });
    let messages = vec![
        entry(prompt.clone(), vec![text(&id, &prompt.id, "Go")]),
        entry(silent, Vec::new()),
        entry(broken, Vec::new()),
    ];
    let shown: Vec<usize> = row_keys(&messages, false)
        .iter()
        .map(|key| key.index)
        .collect();
    assert_eq!(shown, [0, 2]);

    let mut model = loaded(&id);
    let waiting = RunStatus::Retry {
        attempt: 2,
        message: "overloaded".to_owned(),
        next_ms: 1_000,
    };
    assert_eq!(
        status(&mut model, &id, waiting.clone()),
        ModelEffect::Changed
    );
    assert_ne!(RunPhase::from(&model.status), RunPhase::Idle);
    assert_eq!(model.status, waiting);
    assert_eq!(status(&mut model, &id, waiting), ModelEffect::Unchanged);
    assert_eq!(
        status(&mut model, &id, RunStatus::Idle),
        ModelEffect::Changed
    );
    assert_eq!(RunPhase::from(&model.status), RunPhase::Idle);
}

#[test]
fn a_revert_hides_later_messages_and_clearing_it_brings_them_back() -> TestResult {
    let id = SessionId::mint(&crate::IDS);
    let mut model = loaded(&id);
    let keep = user(&id);
    let undo = user(&id);
    let reply = assistant(&id, &undo.id);
    let later = user(&id);
    for change in [
        Change::MessageUpdated(keep.clone().into()),
        Change::PartUpdated(text(&id, &keep.id, "Keep this")),
        Change::MessageUpdated(undo.clone().into()),
        Change::PartUpdated(text(&id, &undo.id, "Undo this")),
        Change::MessageUpdated(reply.clone().into()),
        Change::PartUpdated(text(&id, &reply.id, "Edited the file")),
        Change::MessageUpdated(later.clone().into()),
        Change::PartUpdated(text(&id, &later.id, "And this")),
    ] {
        assert_eq!(model.apply_change(&change), ModelEffect::Changed);
    }
    let whole = model.session.clone().ok_or("a loaded session")?;
    let mut reverted = whole.clone();
    reverted.revert = Some(RevertMarker {
        message_id: undo.id,
        part_id: None,
        snapshot: None,
        diff: None,
    });
    assert_eq!(
        model.apply_change(&Change::SessionUpdated(Box::new(reverted))),
        ModelEffect::Changed
    );
    assert!(matches!(model.header(), HeaderState::Ready(header) if header.reverted));
    assert_eq!(model.messages.len(), 4);
    assert_eq!(row_keys(model.visible_messages(), false).len(), 1);
    assert_eq!(
        model.last_user_message().map(|entry| entry.message.id()),
        Some(&keep.id)
    );

    assert_eq!(
        model.apply_change(&Change::SessionUpdated(Box::new(whole))),
        ModelEffect::Changed
    );
    assert!(matches!(model.header(), HeaderState::Ready(header) if !header.reverted));
    assert_eq!(row_keys(model.visible_messages(), false).len(), 4);
    Ok(())
}
