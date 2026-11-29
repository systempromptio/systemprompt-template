//! A request from the moment the engine raises it to the moment the dock is
//! empty again: shown, answered with a key, cleared, and settled once.

use serde_json::Value;
use systemprompt_engine::run::{EngineEvent, Reply};
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::transcript::ModelEffect;
use systemprompt_harness_views::docks::dock_model::{
    DockAction, DockHead, DockKey, dock_action, head,
};
use systemprompt_harness_views::docks::question_draft::QuestionDraft;
use systemprompt_harness_views::state::session_model::SessionModel;

use super::fixtures::{permission_ask, question, question_ask, strings};
use crate::TestResult;

fn press(model: &SessionModel, key: DockKey<'_>) -> Option<DockAction> {
    let kind = head(model).map(|(shown, _)| shown.kind());
    dock_action(kind, key, false, true)
}

#[test]
fn an_asked_permission_shows_in_the_dock_and_allowing_it_once_empties_the_dock() -> TestResult {
    let session = SessionId::mint(&crate::IDS);
    let ask = permission_ask(&session, Value::Null)?;
    let mut model = SessionModel::new(session.clone());
    let asked = EngineEvent::PermissionAsked(Box::new(ask.clone()));
    assert_eq!(model.apply_event(&asked), ModelEffect::Changed);
    assert!(matches!(head(&model), Some((DockHead::Permission(shown), 0)) if shown.id == ask.id));
    assert_eq!(
        press(&model, DockKey::Activate),
        Some(DockAction::AllowOnce)
    );
    assert!(model.resolve_permission(&ask.id));
    assert!(head(&model).is_none());
    let settled = EngineEvent::PermissionResolved {
        id: ask.id,
        session,
        reply: Reply::Once,
    };
    assert_eq!(model.apply_event(&settled), ModelEffect::Unchanged);
    Ok(())
}

#[test]
fn a_one_answer_question_is_sent_with_enter_and_the_dock_empties() -> TestResult {
    let session = SessionId::mint(&crate::IDS);
    let ask = question_ask(
        &session,
        vec![question("Target?", &["Staging", "Production"], false)],
    )?;
    let mut model = SessionModel::new(session);
    let asked = EngineEvent::QuestionAsked(ask.clone());
    assert_eq!(model.apply_event(&asked), ModelEffect::Changed);
    assert!(matches!(head(&model), Some((DockHead::Question(shown), 0)) if shown.id == ask.id));
    let mut draft = QuestionDraft::new(&ask.questions);
    draft.toggle(0, 1);
    assert_eq!(
        press(&model, DockKey::Activate),
        Some(DockAction::SubmitQuestion)
    );
    assert!(draft.has_answer(&[]));
    assert_eq!(
        draft.answers(&ask.questions, &[]),
        vec![strings(&["Production"])]
    );
    assert!(model.resolve_question(&ask.id));
    assert!(head(&model).is_none());
    Ok(())
}

fn leaves_at_once(key: DockKey<'_>, action: DockAction, answered: bool) -> TestResult {
    let session = SessionId::mint(&crate::IDS);
    let ask = question_ask(&session, vec![question("Target?", &["Staging"], false)])?;
    let mut model = SessionModel::new(session.clone());
    model.questions.push(ask.clone());
    assert_eq!(press(&model, key), Some(action));
    assert!(model.resolve_question(&ask.id));
    assert!(head(&model).is_none());
    assert!(model.error.is_none());
    assert!(!model.resolve_question(&ask.id));
    let settled = EngineEvent::QuestionResolved {
        id: ask.id,
        session,
        answered,
    };
    assert_eq!(model.apply_event(&settled), ModelEffect::Unchanged);
    assert!(head(&model).is_none());
    assert!(model.error.is_none());
    Ok(())
}

#[test]
fn a_question_answered_here_leaves_the_dock_at_once_and_its_later_settlement_changes_nothing()
-> TestResult {
    leaves_at_once(DockKey::Activate, DockAction::SubmitQuestion, true)
}

#[test]
fn a_question_dismissed_here_leaves_the_dock_at_once_and_its_later_settlement_changes_nothing()
-> TestResult {
    leaves_at_once(DockKey::Dismiss, DockAction::DismissQuestion, false)
}

#[test]
#[ignore = "parity ledger: a session's docks hold only the requests raised in that session, so a subagent's request does not show in the session that started it"]
fn a_subagents_permission_request_shows_in_the_session_that_started_it() -> TestResult {
    let parent = SessionId::mint(&crate::IDS);
    let child = SessionId::mint(&crate::IDS);
    let ask = permission_ask(&child, Value::Null)?;
    let mut model = SessionModel::new(parent);
    let asked = EngineEvent::PermissionAsked(Box::new(ask));
    assert_eq!(model.apply_event(&asked), ModelEffect::Changed);
    assert!(head(&model).is_some());
    Ok(())
}
