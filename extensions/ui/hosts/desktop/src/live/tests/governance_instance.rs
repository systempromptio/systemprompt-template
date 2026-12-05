//! Governance decisions over core's scripted instance: a fresh window over
//! the same instance lists the decisions recorded before it started (they
//! outlive a relaunch), a denied call is listed with its rule, and the
//! governor's in-memory log is merged in without a decision twice.

use chrono::{TimeDelta, Utc};
use systemprompt_device::client::{HttpClient, SpClient};
use systemprompt_device::protocol::names::native_session_id;
use systemprompt_engine::run::CallId;
use systemprompt_harness::client::screen::destinations::DestinationAdmission;
use systemprompt_harness::client::screen::governance::{DecisionRecord, PolicySource, Ruling};
use systemprompt_harness::governance::{instance_call_id, instance_decisions};
use systemprompt_identifiers::{McpToolName, TraceId};
use systemprompt_models::bridge::governance_decisions::{DecisionVerdict, GovernanceDecisionView};
use systemprompt_models::session::rules::Action;
use systemprompt_scripted_instance::ScriptedInstance;
use systemprompt_ui_views::frame::FrameIntent;

use super::super::destinations::governance::{self, GovernanceEvent, GovernanceRead, ID, merged};
use super::super::{Event, LiveApp, intents};
use super::brain_instance::session as session_jwt;
use super::{session, signed_in};

const LIMIT: u32 = 100;

fn row(
    id: &str,
    tool: &str,
    verdict: DecisionVerdict,
    reason: &str,
    ago: i64,
) -> GovernanceDecisionView {
    GovernanceDecisionView {
        id: id.to_owned(),
        session_id: native_session_id(session(1).as_str()),
        tool_name: McpToolName::new(tool),
        verdict,
        policy: "blocklist".to_owned(),
        reason: reason.to_owned(),
        trace_id: Some(TraceId::new(format!("trace_{id}"))),
        decided_at: Utc::now() - TimeDelta::seconds(ago),
    }
}

// Why: what one window reads on opening Governance, from the instance.
fn fresh_window(runtime: &tokio::runtime::Runtime, instance: &ScriptedInstance) -> LiveApp {
    let remote = runtime.block_on(async {
        let jwt = session_jwt(instance).await;
        let http = HttpClient::new(
            "harness-governance-tests/0.0.0",
            systemprompt_identifiers::HostId::new("harness"),
        )
        .unwrap_or_else(|e| panic!("{e}"));
        let client = SpClient::new(instance.base_url(), http).unwrap_or_else(|e| panic!("{e}"));
        instance_decisions(&client, &jwt, &session(1), LIMIT)
            .await
            .unwrap_or_else(|e| panic!("{e}"))
    });
    let mut app = signed_in();
    app.on(Event::Enabled(Some(vec![ID.to_owned()])));
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    app.take_effects();
    let open = session(1);
    governance::begin(&mut app, Some(open.clone()));
    app.on(Event::Governance(GovernanceEvent::Read {
        session: Some(open),
        result: Ok(GovernanceRead {
            layers: vec![(PolicySource::User, Vec::new())],
            decisions: merged(remote, Vec::new()),
            at: Utc::now(),
        }),
    }));
    app
}

fn runtime() -> tokio::runtime::Runtime {
    // Why: discard-ok: another test may have installed the provider first.
    let _installed = rustls::crypto::ring::default_provider().install_default();
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap_or_else(|e| panic!("{e}"))
}

fn listed(app: &LiveApp) -> Vec<(String, Action)> {
    app.governance
        .model(
            DestinationAdmission::Admitted,
            governance::line(app),
            Utc::now(),
        )
        .decisions
        .into_iter()
        .map(|d| (d.tool, d.rule.action))
        .collect()
}

#[test]
fn decisions_are_listed_after_a_reload() {
    let runtime = runtime();
    let instance = runtime
        .block_on(
            ScriptedInstance::builder()
                .governance_decision(row("gd_1", "read", DecisionVerdict::Allow, "", 30))
                .governance_decision(row(
                    "gd_2",
                    "bash",
                    DecisionVerdict::Deny,
                    "rm is blocked",
                    10,
                ))
                .start(),
        )
        .unwrap_or_else(|e| panic!("{e}"));
    let first = fresh_window(&runtime, &instance);
    let before = listed(&first);
    assert_eq!(before.len(), 2, "{before:?}");
    drop(first);
    let relaunched = fresh_window(&runtime, &instance);
    assert_eq!(
        listed(&relaunched),
        before,
        "a fresh window lists the same decisions"
    );
}

#[test]
fn a_denied_call_from_the_instance_is_listed() {
    let runtime = runtime();
    let instance = runtime
        .block_on(
            ScriptedInstance::builder()
                .governance_decision(row(
                    "gd_9",
                    "bash",
                    DecisionVerdict::Deny,
                    "network is blocked",
                    5,
                ))
                .start(),
        )
        .unwrap_or_else(|e| panic!("{e}"));
    let app = fresh_window(&runtime, &instance);
    assert_eq!(listed(&app), vec![("bash".to_owned(), Action::Deny)]);
    let held = app
        .governance
        .read
        .as_ref()
        .map(|r| r.decisions.clone())
        .unwrap_or_default();
    assert!(
        held.iter().any(
            |d| matches!(&d.ruling, Ruling::Deny { reason } if reason == "network is blocked")
        )
    );
}

#[test]
fn the_local_log_is_merged_without_a_decision_twice() {
    let now = Utc::now();
    let record = |call: CallId, ago: i64| DecisionRecord {
        session: session(1),
        call,
        tool: "bash".to_owned(),
        subject: String::new(),
        ruling: Ruling::Allow,
        at: now - TimeDelta::seconds(ago),
    };
    let shared = instance_call_id("gd_1").unwrap_or_else(|| panic!("an id"));
    let remote = vec![record(shared.clone(), 20)];
    let older = CallId::try_new("call_old").unwrap_or_else(|e| panic!("{e}"));
    let newer = CallId::try_new("call_new").unwrap_or_else(|e| panic!("{e}"));
    let local = vec![
        record(shared, 20),
        record(older, 30),
        record(newer.clone(), 1),
    ];
    let calls: Vec<CallId> = merged(remote, local).into_iter().map(|r| r.call).collect();
    assert_eq!(calls.len(), 2, "{calls:?}");
    assert_eq!(
        calls.last(),
        Some(&newer),
        "a decision newer than the record is kept"
    );
}
