//! The decisions the Governance page lists.
//!
//! The open session's come first, newest first, then the user's decisions in
//! the window's other sessions, newest first; with no session open, every
//! session's, newest first. Each row names its session as its group, and one
//! tool reported in two casings is listed under the casing it was first seen
//! in.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use systemprompt_engine::config::Action;
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::governance::{
    self as screen, DecisionRecord, session_governance,
};
use systemprompt_ui_views::frame::work::{Place, WorkSubject};
use systemprompt_ui_views::governance::{DecisionFilter, GovernanceDetail, GovernorDecision};
use systemprompt_ui_views::transcript::RowRef;

use super::governance::{GovernanceState, source};

fn row(d: screen::GovernorDecision, session: &SessionId) -> GovernorDecision {
    GovernorDecision {
        id: RowRef(d.id),
        tool: d.tool,
        subject: d.subject,
        rule: d.rule,
        source: source(d.source),
        ago: d.ago,
        group: Some(session.to_string()),
    }
}

// Why: the same tool reported as "Read" by one hook and "read" by another is
// one tool to a reader; the first casing seen names it everywhere.
fn fold_case(rows: &mut [GovernorDecision]) {
    let mut seen: HashMap<String, String> = HashMap::new();
    for d in rows {
        let name = seen
            .entry(d.tool.to_lowercase())
            .or_insert_with(|| d.tool.clone());
        name.clone_into(&mut d.tool);
    }
}

#[must_use]
pub fn listed(
    open: Option<&SessionId>,
    log: &[DecisionRecord],
    now: DateTime<Utc>,
) -> Vec<GovernorDecision> {
    let mut others: Vec<&DecisionRecord> = log
        .iter()
        .filter(|record| open != Some(&record.session))
        .collect();
    others.sort_by_key(|a| std::cmp::Reverse(a.at));
    let mut held: Vec<GovernorDecision> = open.map_or_else(Vec::new, |session| {
        session_governance(session, &[], log, now)
            .decisions
            .into_iter()
            .map(|d| row(d, session))
            .collect()
    });
    held.extend(others.into_iter().flat_map(|record| {
        session_governance(&record.session, &[], std::slice::from_ref(record), now)
            .decisions
            .into_iter()
            .map(|d| row(d, &record.session))
    }));
    fold_case(&mut held);
    held
}

fn matches(d: &GovernorDecision, query: &str) -> bool {
    let query = query.to_lowercase();
    [&d.tool, &d.subject, &d.rule.permission, &d.rule.pattern]
        .iter()
        .any(|text| text.to_lowercase().contains(&query))
}

// Why: the centre's table lists the decisions its filter and search leave;
// a row's group still holds its session's id here.
pub fn narrow(state: &GovernanceState, open: Option<&SessionId>, model: &mut GovernanceDetail) {
    model.wide.place = Place::Centre;
    model.wide.filter = state.filter;
    model.wide.searching = !state.query.is_empty();
    let session = open.map(ToString::to_string);
    model.decisions.retain(|d| {
        let kept = match state.filter {
            DecisionFilter::All => true,
            DecisionFilter::Allowed => d.rule.action == Action::Allow,
            DecisionFilter::Denied => d.rule.action == Action::Deny,
            DecisionFilter::Session => session.is_some() && d.group == session,
        };
        kept && (state.query.is_empty() || matches(d, &state.query))
    });
}

pub fn mark_open(subject: Option<&WorkSubject>, model: &mut GovernanceDetail) {
    if let Some(WorkSubject::Decision { id, .. }) = subject {
        model.wide.selected = Some(RowRef(id.clone()));
    }
}
