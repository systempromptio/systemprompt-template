//! A local session's record on the instance, as the window keeps it. The
//! device's sessions need an enrolled device and a live instance, so these
//! tests drive the window's own bookkeeping through its effects and events:
//! nothing is attached and no fact shows while the instance does not admit
//! device sessions; an opened session is attached once; closing the last
//! tab of an idle session drops it; the fact reads each state; and an
//! approval the engine answered for another device clears the dock.

use systemprompt_engine::run::publish::{PublishRefusal, PublishState};
use systemprompt_engine::run::{
    CallId, EngineEvent, PermissionAsk, PermissionId, Reply, RunStatus,
};
use systemprompt_engine::store::SessionId;

use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::transcript::{ApprovalDecision, ApprovalOutcome};

use super::super::effect::Loaded;
use super::super::publishing::{PublishingEffect, PublishingEvent};
use super::super::{Effect, Event, LiveApp, intents};
use super::{session, signed_in};

fn publishing(effects: &[Effect]) -> Vec<PublishingEffect> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Publishing(effect) => Some(effect.clone()),
            _ => None,
        })
        .collect()
}

fn admitted() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Publishing(PublishingEvent::Admitted(true)));
    app.take_effects();
    app
}

fn heard(app: &mut LiveApp, id: &SessionId, state: PublishState) {
    app.on(Event::Publishing(PublishingEvent::State {
        id: id.clone(),
        state,
    }));
}

#[test]
fn signing_in_asks_whether_the_instance_admits_device_sessions() {
    let mut app = super::app(super::account(
        systemprompt_device::view::AccountStatus::SignedIn,
    ));
    assert!(publishing(&app.take_effects()).contains(&PublishingEffect::Evaluate));
}

#[test]
fn an_instance_that_admits_none_attaches_nothing_and_shows_no_fact() {
    let mut app = signed_in();
    app.on(Event::Publishing(PublishingEvent::Admitted(false)));
    intents::frame(&mut app, FrameIntent::SelectSession(session(1)));
    assert_eq!(publishing(&app.take_effects()).len(), 0);
    heard(&mut app, &session(1), PublishState::Synced);
    assert_eq!(app.record_fact(), None);
    assert!(
        app.detail_facts()
            .is_some_and(|facts| facts.record.is_none())
    );
}

#[test]
fn opening_a_session_attaches_it_once() {
    let mut app = admitted();
    intents::frame(&mut app, FrameIntent::SelectSession(session(2)));
    assert_eq!(
        publishing(&app.take_effects()),
        vec![PublishingEffect::Attach(session(2))]
    );
    intents::frame(&mut app, FrameIntent::SelectSession(session(2)));
    assert_eq!(publishing(&app.take_effects()).len(), 0);
    assert!(app.publishing.is_attached(&session(2)));
}

#[test]
fn closing_the_last_tab_of_an_idle_session_drops_it() {
    let mut app = admitted();
    intents::frame(&mut app, FrameIntent::SelectSession(session(3)));
    app.take_effects();
    app.close_session(&session(3));
    assert_eq!(
        publishing(&app.take_effects()),
        vec![PublishingEffect::Detach(session(3))]
    );
    assert!(!app.publishing.is_attached(&session(3)));
}

#[test]
fn a_running_session_stays_published_after_its_tab_closes() {
    let mut app = admitted();
    intents::frame(&mut app, FrameIntent::SelectSession(session(4)));
    app.take_effects();
    app.statuses.insert(session(4), RunStatus::Busy);
    app.close_session(&session(4));
    assert_eq!(publishing(&app.take_effects()).len(), 0);
    app.statuses.insert(session(4), RunStatus::Idle);
    assert_eq!(
        publishing(&app.take_effects()),
        vec![PublishingEffect::Detach(session(4))]
    );
}

#[test]
fn an_answer_on_admission_attaches_the_open_sessions_again() {
    let mut app = admitted();
    intents::frame(&mut app, FrameIntent::SelectSession(session(5)));
    app.take_effects();
    app.on(Event::Publishing(PublishingEvent::Admitted(true)));
    assert_eq!(
        publishing(&app.take_effects()),
        vec![PublishingEffect::Attach(session(5))]
    );
}

#[test]
fn the_fact_reads_each_state() {
    let mut app = admitted();
    intents::frame(&mut app, FrameIntent::SelectSession(session(6)));
    app.take_effects();
    assert_eq!(app.record_fact(), None);
    let id = session(6);
    heard(&mut app, &id, PublishState::Synced);
    assert_eq!(app.record_fact().as_deref(), Some("Synced to Acme"));
    heard(&mut app, &id, PublishState::Pending { unacknowledged: 3 });
    assert_eq!(app.record_fact().as_deref(), Some("3 events waiting"));
    heard(&mut app, &id, PublishState::Offline { unacknowledged: 1 });
    assert_eq!(
        app.record_fact().as_deref(),
        Some("Offline: 1 event waiting")
    );
    heard(
        &mut app,
        &id,
        PublishState::Refused {
            unacknowledged: 2,
            reason: PublishRefusal::NotOwner,
        },
    );
    assert_eq!(
        app.record_fact().as_deref(),
        Some("Refused: this session belongs to another device")
    );
    assert_eq!(app.toasts.queue.len(), 0);
    assert!(
        app.detail_facts()
            .is_some_and(|facts| facts.record.is_some())
    );
}

fn asking(id: &SessionId) -> PermissionAsk {
    PermissionAsk {
        id: PermissionId::parse(&format!("per_{:026x}", 9)).unwrap_or_else(|e| panic!("{e}")),
        session: id.clone(),
        call_id: CallId::try_new("call_9".to_owned()).unwrap_or_else(|e| panic!("{e}")),
        tool: "bash".to_owned(),
        permission: "bash".to_owned(),
        patterns: vec!["git push".to_owned()],
        always: Vec::new(),
        title: "Run git push".to_owned(),
        metadata: serde_json::Value::Null,
        input: serde_json::Value::Null,
        target: None,
    }
}

#[test]
fn an_approval_answered_by_the_engine_for_another_device_clears_the_dock() {
    let mut app = admitted();
    let id = session(7);
    intents::frame(&mut app, FrameIntent::SelectSession(id.clone()));
    app.take_effects();
    let ask = asking(&id);
    let loaded = Loaded {
        session: None,
        messages: Vec::new(),
        permissions: vec![ask.clone()],
        questions: Vec::new(),
        status: RunStatus::Busy,
    };
    app.on(Event::Loaded {
        id: id.clone(),
        result: Ok(loaded),
    });
    assert!(app.dock.head().is_some());
    app.on(Event::Engine(vec![EngineEvent::PermissionResolved {
        id: ask.id,
        session: id,
        reply: Reply::Once,
    }]));
    assert!(app.dock.head().is_none());
    assert!(
        app.take_effects()
            .iter()
            .all(|e| !matches!(e, Effect::Reply { .. }))
    );
    let decided = app.transcript.record("call_9").map(|r| r.outcome.clone());
    assert_eq!(
        decided,
        Some(ApprovalOutcome::DecidedElsewhere {
            decision: ApprovalDecision::Allowed,
            by: None
        })
    );
}
