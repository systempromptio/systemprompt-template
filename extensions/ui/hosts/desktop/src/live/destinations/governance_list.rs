//! The decisions the Governance page lists.
//!
//! The open session's come first, newest first, then the user's decisions in
//! the window's other sessions, newest first; with no session open, every
//! session's, newest first. Each row names its session as its group, and one
//! tool reported in two casings is listed under the casing it was first seen
//! in.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::governance::{
    self as screen, DecisionRecord, session_governance,
};
use systemprompt_ui_views::governance::GovernorDecision;
use systemprompt_ui_views::transcript::RowRef;

use super::governance::source;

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
