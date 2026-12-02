//! The decisions the Governance page lists: the open session's first,
//! newest first, then the user's decisions in the window's other sessions,
//! newest first; with no session open, every session's, newest first.

use chrono::{DateTime, Utc};
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::governance::{
    self as screen, DecisionRecord, session_governance,
};
use systemprompt_ui_views::governance::GovernorDecision;
use systemprompt_ui_views::transcript::RowRef;

use super::governance::source;

fn row(d: screen::GovernorDecision) -> GovernorDecision {
    GovernorDecision {
        id: RowRef(d.id),
        tool: d.tool,
        subject: d.subject,
        rule: d.rule,
        source: source(d.source),
        ago: d.ago,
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
    let mut held = open.map_or_else(Vec::new, |session| {
        session_governance(session, &[], log, now).decisions
    });
    held.extend(others.into_iter().flat_map(|record| {
        session_governance(&record.session, &[], std::slice::from_ref(record), now).decisions
    }));
    held.into_iter().map(row).collect()
}
