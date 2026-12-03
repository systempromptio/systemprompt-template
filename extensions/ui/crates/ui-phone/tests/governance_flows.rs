// Governance against core's scripted instance: the phone signs in, opens
// Governance from the drawer, lists the decisions the instance holds newest
// first, opens one on its own page, and narrows the list to what was denied,
// all through the shell's presses and the live client, with no unscripted
// request.

use chrono::{TimeDelta, Utc};
use systemprompt_identifiers::{McpToolName, NativeSessionId};
use systemprompt_models::bridge::governance_decisions::{DecisionVerdict, GovernanceDecisionView};
use systemprompt_scripted_instance::ScriptedInstance;
use systemprompt_ui_phone::{Destination, Screen};
use systemprompt_ui_sections::governance::{DecisionFilter, GovernanceLoad};

use crate::flows::{phone, sign_in, until};
use crate::support::{has, settle, tap, words};

fn decided(id: &str, tool: &str, verdict: DecisionVerdict, minutes: i64) -> GovernanceDecisionView {
    GovernanceDecisionView {
        id: id.to_owned(),
        session_id: NativeSessionId::new("session-1"),
        tool_name: McpToolName::new(tool),
        verdict,
        policy: "blocklist".to_owned(),
        reason: "the command is blocked".to_owned(),
        trace_id: None,
        decided_at: Utc::now() - TimeDelta::minutes(minutes),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_decisions_the_instance_holds_are_listed_opened_and_filtered() {
    let instance = ScriptedInstance::builder()
        .governance_decision(decided("gd_read", "read", DecisionVerdict::Allow, 9))
        .governance_decision(decided("gd_bash", "bash", DecisionVerdict::Deny, 2))
        .start()
        .await
        .expect("the instance starts");
    let (mut rt, platform) = phone(&instance);
    sign_in(&mut rt, &platform, &instance).await;
    rt.update(|s, _| s.go(Destination::Governance));
    until(&mut rt, "the decisions", |s| {
        s.governance.decisions().len() == 2
    })
    .await;
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.governance.load(), GovernanceLoad::Ready);
    assert_eq!(
        rt.state.governance.decisions()[0].id.0,
        "gd_bash",
        "newest first"
    );
    assert!(!rt.state.governance.more(), "the instance holds no older");
    tap(&mut rt, "decision-gd_bash");
    until(&mut rt, "the decision's page", |s| {
        s.routes.top() == &Screen::Decision("gd_bash".to_owned())
    })
    .await;
    let said = words(&rt);
    assert!(
        said.contains("blocklist") && said.contains("the command is blocked"),
        "the page says the policy and the reason: {said}"
    );
    rt.update(|s, _| {
        s.back();
    });
    settle(&mut rt);
    tap(&mut rt, "governance-filter");
    settle(&mut rt);
    tap(&mut rt, "governance-filters-denied");
    settle(&mut rt);
    assert_eq!(rt.state.governance.filter, DecisionFilter::Denied);
    assert!(has(&rt, "decision-gd_bash") && !has(&rt, "decision-gd_read"));
    assert!(
        instance.unscripted_requests().is_empty(),
        "{:?}",
        instance.unscripted_requests()
    );
}
