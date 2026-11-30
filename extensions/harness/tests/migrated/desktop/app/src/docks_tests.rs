//! The docks above the composer: the request shown first, what a key does to
//! it, and a request that is answered once.

use std::time::Duration;

use systemprompt_engine::run::{
    CallId, EngineEvent, PermissionAsk, PermissionId, Question, QuestionAsk, QuestionId,
    QuestionOption, Reply,
};
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::transcript::ModelEffect;
use systemprompt_harness_views::docks::dock_model::{
    ARM_DELAY, DockAction, DockHead, DockKey, HeadKind, dock_action, head, is_armed,
};
use systemprompt_harness_views::docks::question_draft::QuestionDraft;
use systemprompt_harness_views::state::session_model::SessionModel;

use crate::TestResult;

fn permission(session: &SessionId) -> TestResult<PermissionAsk> {
    Ok(PermissionAsk {
        id: PermissionId::mint(&crate::IDS),
        session: session.clone(),
        call_id: CallId::try_new("call")?,
        tool: "shell".to_owned(),
        permission: "shell".to_owned(),
        patterns: vec!["cargo test".to_owned()],
        always: Vec::new(),
        title: "cargo test".to_owned(),
        metadata: Default::default(),
        input: Default::default(),
    })
}

fn many_answer_question(session: &SessionId) -> TestResult<QuestionAsk> {
    let option = |label: &str| QuestionOption {
        label: label.to_owned(),
        description: String::new(),
    };
    Ok(QuestionAsk {
        id: QuestionId::mint(&crate::IDS),
        session: session.clone(),
        call_id: CallId::try_new("call")?,
        questions: vec![Question {
            question: "Which?".to_owned(),
            header: String::new(),
            options: vec![option("One"), option("Two")],
            multiple: true,
        }],
    })
}

fn kind(model: &SessionModel) -> Option<HeadKind> {
    head(model).map(|(head, _)| head.kind())
}

#[test]
fn a_lone_many_answer_question_toggles_and_is_sent_with_enter() -> TestResult {
    let session = SessionId::mint(&crate::IDS);
    let ask = many_answer_question(&session)?;
    let mut model = SessionModel::new(session);
    model.questions.push(ask.clone());
    let mut draft = QuestionDraft::new(&ask.questions);
    draft.toggle(0, 1);
    draft.toggle(0, 0);
    draft.toggle(0, 1);
    let enter = dock_action(kind(&model), DockKey::Activate, false, is_armed(ARM_DELAY));
    assert_eq!(enter, Some(DockAction::SubmitQuestion));
    let typed = [String::new()];
    assert!(draft.has_answer(&typed));
    assert_eq!(
        draft.answers(&ask.questions, &typed),
        vec![vec!["One".to_owned()]]
    );
    Ok(())
}

#[test]
fn a_reply_resolves_the_request_once_and_a_second_reply_changes_nothing() -> TestResult {
    let session = SessionId::mint(&crate::IDS);
    let first = permission(&session)?;
    let second = permission(&session)?;
    let mut model = SessionModel::new(session);
    model.permissions.extend([first.clone(), second.clone()]);
    assert!(matches!(head(&model), Some((DockHead::Permission(ask), 1)) if ask.id == first.id));
    assert!(model.resolve_permission(&first.id));
    assert!(!model.resolve_permission(&first.id));
    assert!(matches!(head(&model), Some((DockHead::Permission(ask), 0)) if ask.id == second.id));
    Ok(())
}

#[test]
fn a_resolved_event_settles_a_shown_request_and_is_a_no_op_otherwise() -> TestResult {
    let session = SessionId::mint(&crate::IDS);
    let ask = permission(&session)?;
    let mut model = SessionModel::new(session.clone());
    let resolved = EngineEvent::PermissionResolved {
        id: ask.id.clone(),
        session,
        reply: Reply::Once,
    };
    assert_eq!(model.apply_event(&resolved), ModelEffect::Unchanged);
    model.permissions.push(ask);
    assert_eq!(model.apply_event(&resolved), ModelEffect::Changed);
    assert!(head(&model).is_none());
    assert_eq!(model.apply_event(&resolved), ModelEffect::Unchanged);
    Ok(())
}

#[test]
#[ignore = "parity ledger: dock keys are ignored while a dock text field has focus"]
fn the_dock_shortcuts_work_while_typing_in_its_text_field() {
    let armed = is_armed(ARM_DELAY + Duration::from_millis(1));
    assert_eq!(
        dock_action(Some(HeadKind::Question), DockKey::Activate, true, armed),
        Some(DockAction::SubmitQuestion)
    );
}
