//! The approvals in the composer's place beyond the single Allow that
//! `mod` covers: a denial, one with a typed reason, an Always confirmed
//! after widening, an answer the engine no longer takes, a request decided
//! elsewhere, one decided elsewhere while this window answers it, requests
//! queued behind the head, a call never held twice, and the docks left
//! behind when another session opens.

use systemprompt_engine::run::{
    CallId, EngineEvent, PermissionAsk, PermissionId, Reply, RunStatus,
};
use systemprompt_engine::store::SessionId;

use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::docks::{DockIntent, DockRequest};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::transcript::{
    ApprovalDecision, ApprovalOutcome, ApprovalPhase, RowRef, TranscriptIntent,
};

use super::super::approvals::ANSWER_LAPSED;
use super::super::effect::Loaded;
use super::super::{Effect, Event, LiveApp, intents};
use super::{session, signed_in};

fn asking(id: &SessionId, n: u64, always: &[&str]) -> PermissionAsk {
    PermissionAsk {
        id: PermissionId::parse(&format!("per_{n:026x}")).unwrap_or_else(|e| panic!("{e}")),
        session: id.clone(),
        call_id: CallId::try_new(format!("call_{n}")).unwrap_or_else(|e| panic!("{e}")),
        tool: "bash".to_owned(),
        permission: "bash".to_owned(),
        patterns: vec!["git push".to_owned()],
        always: always.iter().map(|a| (*a).to_owned()).collect(),
        title: format!("Run command {n}"),
        metadata: serde_json::Value::Null,
        input: serde_json::Value::Null,
        target: None,
    }
}

fn with_asks(asks: Vec<PermissionAsk>) -> LiveApp {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::SelectSession(session(8)));
    app.take_effects();
    let loaded = Loaded {
        session: None,
        messages: Vec::new(),
        permissions: asks,
        questions: Vec::new(),
        status: RunStatus::Busy,
    };
    app.on(Event::Loaded {
        id: session(8),
        result: Ok(loaded),
    });
    app.take_effects();
    app
}

fn call(n: u64) -> RowRef {
    RowRef(format!("call_{n}"))
}

fn outcome(app: &LiveApp, n: u64) -> Option<&ApprovalOutcome> {
    app.transcript
        .record(&format!("call_{n}"))
        .map(|r| &r.outcome)
}

fn head_id(app: &LiveApp) -> Option<&str> {
    app.dock.head().map(DockRequest::id)
}

fn head_phase(app: &LiveApp) -> Option<ApprovalPhase> {
    match app.dock.head() {
        Some(DockRequest::Approval(a)) => Some(a.phase.clone()),
        _ => None,
    }
}

#[test]
fn a_denial_goes_to_the_engine_and_lands_in_the_transcript_as_denied() {
    let mut app = with_asks(vec![asking(&session(8), 1, &[])]);
    intents::dock(&mut app, DockIntent::deny(call(1)));
    assert_eq!(
        head_phase(&app),
        Some(ApprovalPhase::Denying { feedback: None })
    );
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Reply { call, reply: Reply::Reject { feedback: None }, .. }] if call == "call_1"
    ));
    app.on(Event::Replied {
        call: "call_1".to_owned(),
        accepted: true,
    });
    assert!(app.dock.head().is_none());
    assert_eq!(
        outcome(&app, 1),
        Some(&ApprovalOutcome::Decided(ApprovalDecision::Denied))
    );
}

#[test]
fn a_typed_reason_reaches_the_engine_with_the_denial() {
    let mut app = with_asks(vec![asking(&session(8), 1, &[])]);
    intents::dock(&mut app, DockIntent::OpenReason(call(1)));
    assert_eq!(head_phase(&app), Some(ApprovalPhase::GivingReason));
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::FocusReason(key)] if key == "dock-reason-call_1-input"
    ));
    *app.dock.text_mut("call_1") = TextEdit::new("Push to a branch instead");
    intents::dock(&mut app, DockIntent::deny(call(1)));
    let effects = app.take_effects();
    assert!(
        matches!(
            &effects[..],
            [Effect::Reply { call, reply: Reply::Reject { feedback: Some(why) }, .. }]
                if call == "call_1" && why == "Push to a branch instead"
        ),
        "{effects:?}"
    );
}

#[test]
fn always_is_sent_only_once_the_widening_is_confirmed() {
    let mut app = with_asks(vec![asking(&session(8), 1, &["git *"])]);
    intents::dock(&mut app, DockIntent::Widen(call(1)));
    assert_eq!(app.take_effects().len(), 0);
    assert_eq!(head_phase(&app), Some(ApprovalPhase::Widening));
    intents::dock(&mut app, DockIntent::ConfirmWiden(call(1)));
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Reply {
            reply: Reply::Always,
            ..
        }]
    ));
    app.on(Event::Replied {
        call: "call_1".to_owned(),
        accepted: true,
    });
    assert_eq!(
        outcome(&app, 1),
        Some(&ApprovalOutcome::Decided(ApprovalDecision::AllowedAlways))
    );
}

#[test]
fn a_request_with_nothing_to_widen_to_offers_no_always() {
    let mut app = with_asks(vec![asking(&session(8), 1, &[])]);
    intents::dock(&mut app, DockIntent::Widen(call(1)));
    assert_eq!(head_phase(&app), Some(ApprovalPhase::Asking));
}

#[test]
fn an_answer_the_engine_no_longer_takes_stays_in_the_dock_with_its_cause() {
    let mut app = with_asks(vec![asking(&session(8), 1, &[])]);
    intents::dock(&mut app, DockIntent::Approve(call(1)));
    assert!(app.dock.head().is_some_and(DockRequest::in_flight));
    app.on(Event::Replied {
        call: "call_1".to_owned(),
        accepted: false,
    });
    let refused = ApprovalPhase::Refused {
        cause: ANSWER_LAPSED.to_owned(),
    };
    assert_eq!(head_phase(&app), Some(refused));
    assert_eq!(app.transcript.records.len(), 0);
}

#[test]
fn a_request_decided_elsewhere_leaves_the_dock_as_decided_elsewhere() {
    let mut app = with_asks(vec![asking(&session(8), 1, &[])]);
    app.on(Event::Engine(vec![EngineEvent::PermissionResolved {
        id: asking(&session(8), 1, &[]).id,
        session: session(8),
        reply: Reply::Reject { feedback: None },
    }]));
    assert!(app.dock.head().is_none());
    assert!(!app.transcript.is_held("call_1"));
    let elsewhere = ApprovalOutcome::DecidedElsewhere {
        decision: ApprovalDecision::Denied,
        by: None,
    };
    assert_eq!(outcome(&app, 1), Some(&elsewhere));
}

#[test]
fn a_resolution_while_this_window_answers_waits_for_the_engines_word() {
    let mut app = with_asks(vec![asking(&session(8), 1, &[])]);
    intents::dock(&mut app, DockIntent::Approve(call(1)));
    app.on(Event::Engine(vec![EngineEvent::PermissionResolved {
        id: asking(&session(8), 1, &[]).id,
        session: session(8),
        reply: Reply::Once,
    }]));
    assert!(app.dock.head().is_some());
    app.on(Event::Replied {
        call: "call_1".to_owned(),
        accepted: true,
    });
    assert!(app.dock.head().is_none());
    assert_eq!(
        outcome(&app, 1),
        Some(&ApprovalOutcome::Decided(ApprovalDecision::Allowed))
    );
}

#[test]
fn requests_queue_once_each_and_the_next_rises_when_the_head_is_answered() {
    let mut app = with_asks(vec![
        asking(&session(8), 1, &[]),
        asking(&session(8), 2, &[]),
    ]);
    app.on(Event::Engine(Vec::new()));
    assert_eq!(app.dock.requests().len(), 2);
    assert_eq!(app.dock.waiting(), 1);
    assert_eq!(head_id(&app), Some("call_1"));
    intents::dock(&mut app, DockIntent::Approve(call(1)));
    app.on(Event::Replied {
        call: "call_1".to_owned(),
        accepted: true,
    });
    assert_eq!(head_id(&app), Some("call_2"));
    assert_eq!(app.dock.waiting(), 0);
}

#[test]
fn a_request_asked_while_the_session_is_open_joins_the_queue() {
    let mut app = with_asks(vec![asking(&session(8), 1, &[])]);
    let next = asking(&session(8), 2, &[]);
    app.on(Event::Engine(vec![EngineEvent::PermissionAsked(Box::new(
        next,
    ))]));
    assert_eq!(app.dock.requests().len(), 2);
    assert!(app.transcript.is_held("call_2"));
}

#[test]
fn a_call_is_never_held_twice() {
    let ask = asking(&session(8), 1, &[]);
    let mut app = with_asks(vec![ask.clone()]);
    app.on(Event::Engine(vec![EngineEvent::PermissionAsked(Box::new(
        ask,
    ))]));
    app.on(Event::Engine(Vec::new()));
    assert_eq!(app.dock.requests().len(), 1);
    intents::dock(&mut app, DockIntent::Approve(call(1)));
    app.on(Event::Replied {
        call: "call_1".to_owned(),
        accepted: true,
    });
    // Why: the engine still lists the call until its own word arrives.
    app.on(Event::Engine(Vec::new()));
    assert!(
        app.dock.head().is_none(),
        "a call just decided is asked again"
    );
    assert_eq!(app.transcript.records.len(), 1);
}

#[test]
fn the_waiting_line_brings_its_request_forward_and_focuses_it() {
    let mut app = with_asks(vec![
        asking(&session(8), 1, &[]),
        asking(&session(8), 2, &[]),
    ]);
    assert_eq!(head_id(&app), Some("call_1"));
    intents::transcript(&mut app, TranscriptIntent::FocusHeld(call(2)));
    assert_eq!(head_id(&app), Some("call_2"));
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::FocusDock))
    );
}

#[test]
fn an_answer_to_a_request_the_dock_does_not_hold_sends_nothing() {
    let mut app = with_asks(vec![asking(&session(8), 1, &[])]);
    intents::dock(&mut app, DockIntent::Approve(call(9)));
    assert_eq!(app.take_effects().len(), 0);
    assert_eq!(head_phase(&app), Some(ApprovalPhase::Asking));
}

#[test]
fn opening_another_session_clears_the_dock() {
    let mut app = with_asks(vec![asking(&session(8), 1, &[])]);
    intents::dock(&mut app, DockIntent::Approve(call(1)));
    intents::frame(&mut app, FrameIntent::SelectSession(session(9)));
    assert!(app.dock.head().is_none());
    assert_eq!(app.transcript.held.len(), 0);
}
