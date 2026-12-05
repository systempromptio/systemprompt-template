//! The turn milestones a following phone is told: a turn's end with its
//! outcome, a retry naming its message, and a subagent's report to its parent.

use systemprompt_engine::run::{EngineEvent, ErrorKind, RunStatus, SessionFailure};
use systemprompt_engine::store::Change;
use systemprompt_harness::members::remote::turns::TurnTracker;
use systemprompt_harness::members::remote::wire::{
    DeskEvent, DeskOutcome, DeskReportSource, DeskReportState,
};
use systemprompt_identifiers::engine::{IdClock, ProjectId, SessionId};
use systemprompt_models::session::{
    AssistantMessage, DiffSummary, JsonMap, Message, Session, UserMessage,
};

const AT: i64 = 1_700_000_000_000;

fn status(session: &SessionId, status: RunStatus) -> EngineEvent {
    EngineEvent::Status {
        session: session.clone(),
        status,
    }
}

fn session(clock: &IdClock, parent: Option<SessionId>, title: &str) -> Session {
    Session {
        id: SessionId::mint(clock),
        project_id: ProjectId::mint(clock),
        parent_id: parent,
        directory: "/work".into(),
        title: title.to_owned(),
        agent: None,
        model: None,
        permission: None,
        revert: None,
        summary: DiffSummary::default(),
        metadata: JsonMap::new(),
        created_at: AT,
        updated_at: AT,
        archived_at: None,
    }
}

#[test]
fn a_root_turn_ends_after_its_last_message() {
    let clock = IdClock::new();
    let mut turns = TurnTracker::default();
    let root = SessionId::mint(&clock);
    let user = UserMessage::new(&clock, root.clone(), "build", "model");
    let reply = AssistantMessage::new(&clock, root.clone(), user.id.clone(), "build", "model");
    assert_eq!(turns.on_engine(&status(&root, RunStatus::Idle), AT), None);
    assert_eq!(turns.on_engine(&status(&root, RunStatus::Busy), AT), None);
    turns.observe(&Change::MessageUpdated(Message::from(user)));
    turns.observe(&Change::MessageUpdated(Message::from(reply.clone())));
    let retry = RunStatus::Retry {
        attempt: 2,
        message: "overloaded".to_owned(),
        next_ms: 500,
    };
    assert_eq!(
        turns.on_engine(&status(&root, retry), AT),
        Some(DeskEvent::Retrying {
            session_id: root.clone(),
            message_id: reply.id.clone(),
            attempt: 2,
            at: AT,
            message: "overloaded".to_owned(),
        })
    );
    assert_eq!(
        turns.on_engine(&status(&root, RunStatus::Idle), AT),
        Some(DeskEvent::TurnEnded {
            session_id: root.clone(),
            after: Some(reply.id),
            at: AT,
            outcome: DeskOutcome::Succeeded,
            error: None,
        })
    );
    assert_eq!(turns.on_engine(&status(&root, RunStatus::Idle), AT), None);
}

#[test]
fn a_failed_turn_ends_failed() {
    let clock = IdClock::new();
    let mut turns = TurnTracker::default();
    let root = SessionId::mint(&clock);
    turns.on_engine(&status(&root, RunStatus::Busy), AT);
    let error = SessionFailure {
        kind: ErrorKind::Busy,
        message: "down".to_owned(),
    };
    turns.on_engine(
        &EngineEvent::SessionError {
            session: root.clone(),
            error,
        },
        AT,
    );
    let Some(DeskEvent::TurnEnded { outcome, after, .. }) =
        turns.on_engine(&status(&root, RunStatus::Idle), AT)
    else {
        panic!("the turn ends");
    };
    assert_eq!(outcome, DeskOutcome::Failed);
    assert_eq!(after, None);
}

#[test]
fn a_subagent_reports_to_its_parent() {
    let clock = IdClock::new();
    let mut turns = TurnTracker::default();
    let parent = session(&clock, None, "Release notes");
    let child = session(&clock, Some(parent.id.clone()), "Read the changelog");
    turns.observe(&Change::SessionCreated(Box::new(parent.clone())));
    turns.observe(&Change::SessionCreated(Box::new(child.clone())));
    turns.on_engine(&status(&child.id, RunStatus::Busy), AT);
    assert_eq!(
        turns.on_engine(&status(&child.id, RunStatus::Idle), AT),
        Some(DeskEvent::Reported {
            session_id: parent.id.clone(),
            after: None,
            at: AT,
            source: Some(DeskReportSource::Subagent {
                session_id: child.id.clone(),
            }),
            state: DeskReportState::Completed,
            text: "Read the changelog".to_owned(),
            description: None,
        })
    );
}
