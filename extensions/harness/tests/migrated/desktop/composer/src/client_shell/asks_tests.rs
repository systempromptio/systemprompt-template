//! The permission asks a session shows: only its own, from the snapshot and
//! from the event feed, and what a snapshot read before a reply brings back.

use systemprompt_engine::run::{
    CallId, EngineEvent, PermissionAsk, PermissionId, Reply, RunStatus,
};
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::session_header::RunPhase;
use systemprompt_harness::client::screen::transcript::ModelEffect;
use systemprompt_harness_views::state::session_model::{SessionModel, Snapshot};

use crate::TestResult;
use crate::transcript_client::fixtures::loaded;

fn ask(session: &SessionId) -> TestResult<PermissionAsk> {
    Ok(PermissionAsk {
        id: PermissionId::mint(&crate::IDS),
        session: session.clone(),
        call_id: CallId::try_new("call")?,
        tool: "read".to_owned(),
        permission: "read".to_owned(),
        patterns: vec!["src/a.rs".to_owned()],
        always: Vec::new(),
        title: "src/a.rs".to_owned(),
        metadata: Default::default(),
        input: Default::default(),
    })
}

fn snapshot(model: &SessionModel, permissions: Vec<PermissionAsk>) -> Snapshot {
    Snapshot {
        session: model.session.clone(),
        messages: Vec::new(),
        todos: Vec::new(),
        permissions,
        questions: Vec::new(),
        status: RunStatus::Idle,
    }
}

#[test]
fn a_snapshot_shows_only_the_asks_of_its_own_session() -> TestResult {
    let id = SessionId::mint(&crate::IDS);
    let other = SessionId::mint(&crate::IDS);
    let mut model = loaded(&id);
    let own = ask(&id)?;
    let read = snapshot(&model, vec![ask(&other)?, own.clone()]);
    model.load(read);
    assert_eq!(model.permissions, vec![own]);
    Ok(())
}

#[test]
fn an_ask_raised_for_another_session_is_not_shown() -> TestResult {
    let id = SessionId::mint(&crate::IDS);
    let other = SessionId::mint(&crate::IDS);
    let mut model = loaded(&id);
    let event = EngineEvent::PermissionAsked(Box::new(ask(&other)?));
    assert_eq!(model.apply_event(&event), ModelEffect::Unchanged);
    assert!(model.permissions.is_empty());
    Ok(())
}

#[test]
fn a_run_status_of_another_session_changes_nothing_here() {
    let id = SessionId::mint(&crate::IDS);
    let other = SessionId::mint(&crate::IDS);
    let mut model = loaded(&id);
    let event = EngineEvent::Status {
        session: other,
        status: RunStatus::Busy,
    };
    assert_eq!(model.apply_event(&event), ModelEffect::Unchanged);
    assert_eq!(RunPhase::from(&model.status), RunPhase::Idle);
}

#[test]
#[ignore = "parity ledger: a snapshot read before a reply replaces the asks wholesale and brings the answered ask back"]
fn a_snapshot_read_before_a_reply_does_not_bring_the_answered_ask_back() -> TestResult {
    let id = SessionId::mint(&crate::IDS);
    let mut model = loaded(&id);
    let pending = ask(&id)?;
    let stale = snapshot(&model, vec![pending.clone()]);
    model.apply_event(&EngineEvent::PermissionAsked(Box::new(pending.clone())));
    model.apply_event(&EngineEvent::PermissionResolved {
        id: pending.id.clone(),
        session: id,
        reply: Reply::Once,
    });
    model.load(stale);
    assert!(model.permissions.is_empty());
    Ok(())
}
