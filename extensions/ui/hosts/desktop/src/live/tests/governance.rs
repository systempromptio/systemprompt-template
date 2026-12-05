//! The Governance destination: listed only while the instance admits it,
//! opened only when admitted, reading the rules and decisions on open and on
//! Retry, and its page loading, empty, failed and stale as the reads answer.

use chrono::Utc;
use systemprompt_engine::run::CallId;
use systemprompt_harness::client::screen::destinations::DestinationAdmission;
use systemprompt_harness::client::screen::governance::{
    DecisionRecord, InstanceName, PolicySource, Ruling, SyncLine,
};
use systemprompt_models::session::rules::{Action, Rule};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};
use systemprompt_ui_views::governance::{self as views, GovernanceIntent, LiveLine, PageLoad};
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::governance::{
    self, GovernanceEffect, GovernanceEvent, GovernanceRead, ID, ReadFailure,
};
use super::super::destinations::page_key;
use super::super::{Effect, Event, intents, work};
use super::{session, signed_in};

fn enabled(ids: &[&str]) -> Event {
    Event::Enabled(Some(ids.iter().map(|id| (*id).to_owned()).collect()))
}

fn read(rules: Vec<Rule>, decisions: Vec<DecisionRecord>) -> GovernanceRead {
    GovernanceRead {
        layers: vec![(PolicySource::User, rules)],
        decisions,
        at: Utc::now(),
    }
}

fn line() -> LiveLine {
    LiveLine {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        instance: InstanceName::Label("Acme".to_owned()),
        sync: SyncLine::NoSync,
        policy: views::PolicySource::Instance,
        scope: "acme".to_owned(),
        last: None,
    }
}

#[test]
fn governance_is_listed_only_when_admitted_and_disabled_otherwise() {
    let mut app = signed_in();
    assert!(governance::entry(&app).is_none());
    app.on(enabled(&["brain"]));
    assert!(governance::entry(&app).is_none());
    let row = app.destinations().into_iter().find(|d| d.id == ID);
    assert!(row.is_some_and(|d| d.unavailable.is_some()));
    app.on(enabled(&[ID]));
    assert!(governance::entry(&app).is_some_and(|d| d.unavailable.is_none()));
    assert_eq!(app.destinations().iter().filter(|d| d.id == ID).count(), 1);
}

#[test]
fn governance_not_admitted_takes_no_press() {
    let mut app = signed_in();
    app.on(enabled(&["brain"]));
    app.take_effects();
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    assert!(!governance::is_open(&app));
    assert!(
        app.take_effects()
            .iter()
            .all(|e| matches!(e, Effect::WakeToasts(_))),
        "only the toast that says why"
    );
    assert_eq!(app.toasts.queue.shown().len(), 1);
}

#[test]
fn opening_reads_and_a_failure_before_any_answer_is_drawn_with_retry() {
    let mut app = signed_in();
    app.on(enabled(&[ID]));
    app.take_effects();
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    assert!(governance::is_open(&app));
    let reads: Vec<_> = app
        .take_effects()
        .into_iter()
        .filter(|e| matches!(e, Effect::Governance(_)))
        .collect();
    assert!(matches!(
        &reads[..],
        [Effect::Governance(GovernanceEffect::Read {
            session: None,
            project: Some(_),
            ..
        })]
    ));
    assert_eq!(app.governance.load(Utc::now()), PageLoad::Loading);
    let failure = ReadFailure::Invalid("settings.json".to_owned());
    app.on(Event::Governance(GovernanceEvent::Read {
        session: None,
        result: Err(failure),
    }));
    assert!(matches!(
        app.governance.load(Utc::now()),
        PageLoad::Failed { .. }
    ));
    governance::intent(&mut app, GovernanceIntent::RetryLoad);
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Governance(GovernanceEffect::Read { .. })]
    ));
    assert_eq!(app.governance.load(Utc::now()), PageLoad::Loading);
}

#[test]
fn an_empty_read_is_empty_and_a_later_failure_keeps_it_stale() {
    let mut app = signed_in();
    governance::begin(&mut app, None);
    governance::settle(&mut app, None, Ok(read(Vec::new(), Vec::new())));
    assert_eq!(app.governance.load(Utc::now()), PageLoad::Empty);
    governance::settle(
        &mut app,
        None,
        Ok(read(
            vec![Rule::new("bash", "git *", Action::Allow)],
            Vec::new(),
        )),
    );
    assert_eq!(app.governance.load(Utc::now()), PageLoad::Ready);
    governance::settle(
        &mut app,
        None,
        Err(ReadFailure::Unreadable("settings.json".to_owned())),
    );
    assert!(matches!(
        app.governance.load(Utc::now()),
        PageLoad::Stale { .. }
    ));
}

#[test]
fn the_session_decisions_are_drawn_newest_first_and_another_session_is_dropped() {
    let mut app = signed_in();
    let open = session(1);
    governance::begin(&mut app, Some(open.clone()));
    let denied = DecisionRecord {
        session: open.clone(),
        call: CallId::try_new("call_1".to_owned()).unwrap_or_else(|e| panic!("{e}")),
        tool: "bash".to_owned(),
        subject: "rm -rf /".to_owned(),
        ruling: Ruling::Deny {
            reason: "blocked".to_owned(),
        },
        at: Utc::now(),
    };
    governance::settle(
        &mut app,
        Some(&session(2)),
        Ok(read(Vec::new(), vec![denied.clone()])),
    );
    assert_eq!(app.governance.load(Utc::now()), PageLoad::Loading);
    governance::settle(
        &mut app,
        Some(&open),
        Ok(read(
            vec![Rule::new("read", "*", Action::Allow)],
            vec![denied],
        )),
    );
    let model = app
        .governance
        .model(DestinationAdmission::Admitted, line(), Utc::now());
    assert_eq!(model.applied.len(), 1);
    assert_eq!(model.decisions.len(), 1);
    assert_eq!(model.decisions[0].rule.action, Action::Deny);
    assert_eq!(
        model.line.last.as_ref().map(|l| l.action),
        Some(Action::Deny)
    );
}

#[test]
fn with_no_session_open_the_page_reads_for_none_and_asks_for_nothing() {
    let mut app = signed_in();
    app.on(enabled(&[ID]));
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    app.take_effects();
    assert!(app.governance.session.is_none());
    let model = app
        .governance
        .model(DestinationAdmission::Admitted, line(), Utc::now());
    assert!(!model.ask);
    governance::intent(
        &mut app,
        GovernanceIntent::AskForAccess(RowRef("d1".to_owned())),
    );
    assert!(app.take_effects().is_empty());
}

#[test]
fn the_governance_keys_act_while_its_page_is_open() {
    use systemprompt_ui_views::components::theme::rune::edit::Mods;
    use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent};
    let mut app = signed_in();
    app.on(enabled(&[ID]));
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    app.take_effects();
    let mut mods = Mods {
        cmd: true,
        ..Mods::default()
    };
    if cfg!(target_os = "macos") {
        mods.logo = true;
    } else {
        mods.ctrl = true;
    }
    assert!(page_key(
        &mut app,
        &KeyEvent {
            key: Key::Text("r".to_owned()),
            mods
        }
    ));
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Governance(GovernanceEffect::Read { .. })]
    ));
}

#[test]
fn a_decision_row_opens_that_decision_in_the_working_pane() {
    let mut app = signed_in();
    app.on(enabled(&[ID]));
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    app.take_effects();
    let open = session(1);
    let denied = DecisionRecord {
        session: open.clone(),
        call: CallId::try_new("call_1".to_owned()).unwrap_or_else(|e| panic!("{e}")),
        tool: "bash".to_owned(),
        subject: "rm -rf /".to_owned(),
        ruling: Ruling::Deny {
            reason: "blocked".to_owned(),
        },
        at: Utc::now(),
    };
    governance::begin(&mut app, Some(open.clone()));
    governance::settle(&mut app, Some(&open), Ok(read(Vec::new(), vec![denied])));
    let model = app
        .governance
        .model(DestinationAdmission::Admitted, line(), Utc::now());
    let id = model.decisions[0].id.clone();
    governance::intent(&mut app, GovernanceIntent::OpenDecision(id.clone()));
    assert_eq!(
        app.work.pane.current(),
        Some(&WorkSubject::Decision {
            id: id.0,
            title: "bash rm -rf /".to_owned()
        })
    );
    governance::intent(
        &mut app,
        GovernanceIntent::OpenDecision(RowRef("absent".to_owned())),
    );
    assert!(matches!(
        app.work.pane.current(),
        Some(WorkSubject::Decision { .. })
    ));
}

#[test]
fn a_decision_opened_from_anywhere_reads_on_arrival() {
    let mut app = signed_in();
    app.on(enabled(&[ID]));
    app.take_effects();
    work::work(
        &mut app,
        WorkIntent::Open(WorkSubject::Decision {
            id: "call_1".to_owned(),
            title: "bash rm -rf /".to_owned(),
        }),
    );
    assert!(governance::is_open(&app));
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Governance(GovernanceEffect::Read { .. }))),
        "arriving on a decision reads the rules and decisions"
    );
    assert_eq!(app.governance.load(Utc::now()), PageLoad::Loading);
}

#[test]
fn a_denied_call_is_listed_with_its_rule() {
    let mut app = signed_in();
    app.on(enabled(&[ID]));
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    app.take_effects();
    let open = session(3);
    let denied = DecisionRecord {
        session: open.clone(),
        call: CallId::try_new("call_9".to_owned()).unwrap_or_else(|e| panic!("{e}")),
        tool: "bash".to_owned(),
        subject: "curl evil.example".to_owned(),
        ruling: Ruling::Deny {
            reason: "network is blocked".to_owned(),
        },
        at: Utc::now(),
    };
    governance::begin(&mut app, Some(open.clone()));
    app.on(Event::Governance(GovernanceEvent::Read {
        session: Some(open),
        result: Ok(read(Vec::new(), vec![denied])),
    }));
    let model = app
        .governance
        .model(DestinationAdmission::Admitted, line(), Utc::now());
    assert_eq!(model.load, PageLoad::Ready);
    let listed: Vec<_> = model
        .decisions
        .iter()
        .map(|d| (d.tool.as_str(), d.subject.as_str(), d.rule.action))
        .collect();
    assert_eq!(listed, vec![("bash", "curl evil.example", Action::Deny)]);
}

fn tool_change(
    call: &str,
    state: systemprompt_models::session::ToolState,
) -> systemprompt_engine::store::Change {
    use systemprompt_engine::store::{CallId as PartCallId, Change, IdClock};
    use systemprompt_models::session::{Part, PartBody, UserMessage};
    let clock = IdClock::new();
    let message = UserMessage::new(&clock, session(1), "build", "scripted-model");
    let body = PartBody::Tool {
        call_id: PartCallId::try_new(call.to_owned()).unwrap_or_else(|e| panic!("{e}")),
        tool: "bash".to_owned(),
        state: Box::new(state),
    };
    Change::PartUpdated(Part::new(&clock, session(1), message.id, body))
}

fn reads(app: &mut super::super::LiveApp) -> usize {
    app.take_effects()
        .iter()
        .filter(|e| matches!(e, Effect::Governance(GovernanceEffect::Read { .. })))
        .count()
}

#[test]
fn a_decided_call_reads_the_open_page_once() {
    use systemprompt_models::session::ToolState;
    let input = || serde_json::json!({ "command": "ls" });
    let running = || ToolState::Running {
        input: input(),
        title: None,
        metadata: serde_json::Map::default(),
        started: 0,
    };
    let mut app = signed_in();
    app.on(enabled(&[ID]));
    governance::follow_decided(&mut app, &[tool_change("call_a", running())]);
    assert_eq!(reads(&mut app), 0, "a closed page reads nothing");

    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    app.take_effects();
    governance::follow_decided(
        &mut app,
        &[tool_change("call_b", ToolState::Pending { input: input() })],
    );
    assert_eq!(reads(&mut app), 0, "a call not yet decided reads nothing");
    governance::follow_decided(
        &mut app,
        &[
            tool_change("call_b", running()),
            tool_change("call_b", running()),
        ],
    );
    assert_eq!(reads(&mut app), 1, "a decided call reads once");
    governance::follow_decided(&mut app, &[tool_change("call_b", running())]);
    assert_eq!(reads(&mut app), 0, "its later updates read nothing");
    governance::follow_decided(&mut app, &[tool_change("call_c", running())]);
    assert_eq!(reads(&mut app), 1, "the next decided call reads again");
}

fn decided(session: systemprompt_engine::store::SessionId, call: &str, ago: i64) -> DecisionRecord {
    DecisionRecord {
        session,
        call: CallId::try_new(call.to_owned()).unwrap_or_else(|e| panic!("{e}")),
        tool: "read".to_owned(),
        subject: "blocklist".to_owned(),
        ruling: Ruling::Allow,
        at: Utc::now() - chrono::TimeDelta::seconds(ago),
    }
}

fn listed_calls(app: &super::super::LiveApp) -> Vec<String> {
    app.governance
        .model(DestinationAdmission::Admitted, line(), Utc::now())
        .decisions
        .into_iter()
        .map(|d| d.id.0)
        .collect()
}

// Opened from the sidebar with no session, every session's decisions are
// listed, newest first; with a session open its own come first, then the
// other sessions', newest first.
#[test]
fn decisions_are_listed_across_sessions_with_the_open_one_first() {
    let log = vec![
        decided(session(1), "call_a", 30),
        decided(session(2), "call_b", 10),
        decided(session(1), "call_c", 20),
        decided(session(2), "call_d", 40),
    ];
    let mut app = signed_in();
    app.on(enabled(&[ID]));
    governance::begin(&mut app, None);
    app.on(Event::Governance(GovernanceEvent::Read {
        session: None,
        result: Ok(read(Vec::new(), log.clone())),
    }));
    assert_eq!(listed_calls(&app), ["call_b", "call_c", "call_a", "call_d"]);
    let open = session(1);
    governance::begin(&mut app, Some(open.clone()));
    app.on(Event::Governance(GovernanceEvent::Read {
        session: Some(open),
        result: Ok(read(Vec::new(), log)),
    }));
    assert_eq!(listed_calls(&app), ["call_c", "call_a", "call_b", "call_d"]);
}
