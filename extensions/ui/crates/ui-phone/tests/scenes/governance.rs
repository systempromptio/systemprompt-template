// Governance's scenes: the phone given what a read answered, then pressed
// as a person would, so each picture is a state the section reaches.

use chrono::TimeDelta;
use systemprompt_ui_phone::{PhoneState, Screen};
use systemprompt_ui_sections::governance::{
    DecisionRow, GovernanceAnswer, GovernanceAsked, GovernanceCapability, GovernanceIntent,
    GovernanceProblem, GovernanceRead, Outcome, RuleSource, answer,
};
use systemprompt_ui_sections::row::RowRef;

use crate::support::{COMPACT, minutes_ago, now, signed_in};

fn row(id: &str, call: (&str, &str), outcome: Outcome, minutes: i64) -> DecisionRow {
    let denied = outcome == Outcome::Denied;
    DecisionRow {
        id: RowRef(id.to_owned()),
        tool: call.0.to_owned(),
        subject: call.1.to_owned(),
        outcome,
        source: RuleSource::Instance,
        policy: Some(if denied { "secret_scan" } else { "scope_check" }.to_owned()),
        reason: denied.then(|| "The command removes files outside the workspace.".to_owned()),
        at: minutes_ago(minutes),
        session: Some(RowRef("session-1".to_owned())),
        trace: Some(format!("trace-{id}")),
    }
}

const DAY: i64 = 24 * 60;

pub(crate) fn heard(more: bool) -> GovernanceRead {
    GovernanceRead {
        rules: Vec::new(),
        decisions: vec![
            row("d1", ("Read", "src/lib.rs"), Outcome::Allowed, 4),
            row("d2", ("Bash", "rm -rf build"), Outcome::Denied, 12),
            row("d3", ("Write", "docs/plan.md"), Outcome::Warned, 47),
            row(
                "d4",
                ("WebFetch", "https://example.com/api"),
                Outcome::Pending,
                90,
            ),
            row("d5", ("Edit", "Cargo.toml"), Outcome::Allowed, DAY + 30),
            row("d6", ("Bash", "cargo publish"), Outcome::Denied, DAY + 95),
            row("d7", ("Read", "README.md"), Outcome::Allowed, 3 * DAY),
        ],
        more,
        at: now(),
    }
}

pub(crate) fn governance_loading() -> PhoneState {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Governance);
    state
}

pub(crate) fn governance() -> PhoneState {
    let mut state = governance_loading();
    answer(&mut state, GovernanceAnswer::Read(Box::new(heard(false))));
    state
}

pub(crate) fn governance_more() -> PhoneState {
    let mut state = governance_loading();
    answer(&mut state, GovernanceAnswer::Read(Box::new(heard(true))));
    state
}

pub(crate) fn governance_empty() -> PhoneState {
    let mut state = governance_loading();
    let mut read = heard(false);
    read.decisions.clear();
    answer(&mut state, GovernanceAnswer::Read(Box::new(read)));
    state
}

pub(crate) fn governance_denied() -> PhoneState {
    let mut state = governance();
    state.governance_intent(GovernanceIntent::Show(
        systemprompt_ui_sections::governance::DecisionFilter::Denied,
    ));
    state
}

pub(crate) fn governance_filter() -> PhoneState {
    let mut state = governance();
    state.governance_intent(GovernanceIntent::ChooseFilter);
    state
}

pub(crate) fn governance_decision() -> PhoneState {
    let mut state = governance();
    state.governance_intent(GovernanceIntent::Open(RowRef("d2".to_owned())));
    state
}

fn refused(problem: GovernanceProblem) -> PhoneState {
    let mut state = governance_loading();
    let asked = GovernanceAsked::Read;
    answer(&mut state, GovernanceAnswer::Refused { asked, problem });
    state
}

pub(crate) fn governance_withheld() -> PhoneState {
    refused(GovernanceProblem::Withheld {
        capability: GovernanceCapability::Decisions,
    })
}

pub(crate) fn governance_failed() -> PhoneState {
    refused(GovernanceProblem::Unreachable)
}

pub(crate) fn governance_stale() -> PhoneState {
    let mut state = governance();
    state.now = now() + TimeDelta::minutes(20);
    let (asked, problem) = (GovernanceAsked::Read, GovernanceProblem::Unreachable);
    answer(&mut state, GovernanceAnswer::Refused { asked, problem });
    state
}
