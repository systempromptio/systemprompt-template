//! The Governance section drawn where it has the width: the section's rows
//! and read projected onto what the centre, the pane and the decision's
//! record draw, with the facts of the frame around them (the instance's
//! admission, the live line, the clock and the session the window is on).

use chrono::{DateTime, Utc};
use systemprompt_models::session::rules::{Action, Rule};
use systemprompt_models::session::time::ago;
use systemprompt_ui_screens::destinations::DestinationAdmission;
use systemprompt_ui_sections::governance::{
    DecisionRow, GovernanceLoad, GovernanceState, Outcome, RuleLine, RuleSource,
};

use super::model::{
    AppliedRule, DecisionsWide, GovernanceDetail, GovernorDecision, LastDecision, LiveLine,
    PolicySource,
};
use super::states::PageLoad;
use crate::frame::work::Place;
use crate::transcript::RowRef;

/// What the frame around the section knows and the section does not.
#[derive(Debug, Clone)]
pub struct GovernanceFrame<'a> {
    pub admission: DestinationAdmission,
    pub line: LiveLine,
    pub now: DateTime<Utc>,
    // Why: the session the window is on, for the session filter and the
    // live line's last decision.
    pub session: Option<&'a RowRef>,
    // Why: Ask for access is drawn only where the host can send the ask.
    pub ask: bool,
}

#[must_use]
pub const fn action(outcome: Outcome) -> Action {
    match outcome {
        Outcome::Allowed | Outcome::Warned => Action::Allow,
        Outcome::Asked | Outcome::Pending => Action::Ask,
        Outcome::Denied => Action::Deny,
    }
}

#[must_use]
pub const fn policy_source(source: RuleSource) -> PolicySource {
    match source {
        RuleSource::Instance => PolicySource::Instance,
        RuleSource::Organisation => PolicySource::Organisation,
        RuleSource::User => PolicySource::User,
        RuleSource::Project => PolicySource::Project,
        RuleSource::Default => PolicySource::Default,
    }
}

fn applied(line: &RuleLine) -> AppliedRule {
    AppliedRule {
        id: line.id.clone(),
        rule: Rule::new(
            line.permission.clone(),
            line.pattern.clone(),
            action(line.outcome),
        ),
        source: policy_source(line.source),
    }
}

// Why: the governor's ruling is read as a rule set on this tool and subject.
fn decided(d: &DecisionRow, now: DateTime<Utc>) -> GovernorDecision {
    GovernorDecision {
        id: d.id.clone(),
        tool: d.tool.clone(),
        subject: d.subject.clone(),
        rule: Rule::new(d.tool.clone(), d.subject.clone(), action(d.outcome)),
        source: policy_source(d.source),
        ago: ago(d.at, now),
        group: d.session.as_ref().map(|session| session.0.clone()),
    }
}

#[must_use]
pub fn page_load(state: &GovernanceState, now: DateTime<Utc>) -> PageLoad {
    match state.load() {
        GovernanceLoad::Loading => PageLoad::Loading,
        GovernanceLoad::Ready => PageLoad::Ready,
        GovernanceLoad::Empty => PageLoad::Empty,
        GovernanceLoad::Failed { cause } | GovernanceLoad::Refused { reason: cause } => {
            PageLoad::Failed { cause }
        },
        GovernanceLoad::Stale { since, cause } => PageLoad::Stale {
            since: ago(since, now),
            cause,
        },
    }
}

// Why: the line's last decision is the newest the open session holds.
fn last(state: &GovernanceState, frame: &GovernanceFrame<'_>) -> Option<LastDecision> {
    let own = frame.session?;
    state
        .decisions()
        .iter()
        .filter(|d| d.session.as_ref() == Some(own))
        .max_by_key(|d| d.at)
        .map(|d| LastDecision {
            action: action(d.outcome),
            tool: d.tool.clone(),
            ago: ago(d.at, frame.now),
        })
}

// Why: everything read, as the pane's detail draws it; the centre narrows
// it with [`narrow`].
#[must_use]
pub fn drawn(state: &GovernanceState, frame: GovernanceFrame<'_>) -> GovernanceDetail {
    let held = last(state, &frame);
    let mut line = frame.line;
    line.last = held.or(line.last);
    let read = state.read.as_ref();
    GovernanceDetail {
        admission: frame.admission,
        load: page_load(state, frame.now),
        line,
        applied: read.map_or_else(Vec::new, |r| r.rules.iter().map(applied).collect()),
        decisions: state
            .decisions()
            .iter()
            .map(|d| decided(d, frame.now))
            .collect(),
        ask: frame.ask,
        wide: DecisionsWide::default(),
    }
}

// Why: the centre's table lists the decisions the section's filter and
// search leave.
pub fn narrow(state: &GovernanceState, session: Option<&RowRef>, model: &mut GovernanceDetail) {
    model.wide.place = Place::Centre;
    model.wide.filter = state.filter;
    model.wide.searching = !state.query.is_empty();
    let kept = state.listed(session);
    model
        .decisions
        .retain(|d| kept.iter().any(|listed| listed.id == d.id));
}
