//! One read as the Governance section's rows.
//!
//! The rules layer by layer, and the decisions: the open session's first,
//! newest first, then the user's decisions in the window's other sessions,
//! newest first; with no session open, every session's, newest first. Each
//! decision names its session, and one tool reported in two casings is
//! listed under the casing it was first seen in.

use std::collections::HashMap;

use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::governance::{DecisionRecord, Ruling};
use systemprompt_models::session::rules::Action;
use systemprompt_ui_sections::governance::{
    DecisionRow, GovernanceRead as Rows, Outcome, RuleLine, RuleSource,
};
use systemprompt_ui_views::transcript::RowRef;

use super::governance::{GovernanceRead, session_row, source};

const fn outcome(action: Action) -> Outcome {
    match action {
        Action::Allow => Outcome::Allowed,
        Action::Ask => Outcome::Asked,
        Action::Deny => Outcome::Denied,
    }
}

// Why: the governor is the instance's policy, so its ruling is read as
// the instance's on this tool and subject.
fn decision(record: &DecisionRecord) -> DecisionRow {
    DecisionRow {
        id: RowRef(record.call.as_str().to_owned()),
        tool: record.tool.clone(),
        subject: record.subject.clone(),
        outcome: outcome(record.ruling.action()),
        source: RuleSource::Instance,
        policy: None,
        reason: match &record.ruling {
            Ruling::Allow => None,
            Ruling::Deny { reason } => Some(reason.clone()),
        },
        at: record.at,
        session: Some(session_row(&record.session)),
        trace: None,
    }
}

// Why: the same tool reported as "Read" by one hook and "read" by another is
// one tool to a reader; the first casing seen names it everywhere.
fn fold_case(rows: &mut [DecisionRow]) {
    let mut seen: HashMap<String, String> = HashMap::new();
    for d in rows {
        let name = seen
            .entry(d.tool.to_lowercase())
            .or_insert_with(|| d.tool.clone());
        name.clone_into(&mut d.tool);
    }
}

#[must_use]
pub fn listed(open: Option<&SessionId>, log: &[DecisionRecord]) -> Vec<DecisionRow> {
    let (mut own, mut others): (Vec<&DecisionRecord>, Vec<&DecisionRecord>) =
        log.iter().partition(|record| open == Some(&record.session));
    own.sort_by_key(|record| std::cmp::Reverse(record.at));
    others.sort_by_key(|record| std::cmp::Reverse(record.at));
    let mut held: Vec<DecisionRow> = own.into_iter().chain(others).map(decision).collect();
    fold_case(&mut held);
    held
}

fn rules(read: &GovernanceRead) -> Vec<RuleLine> {
    read.layers
        .iter()
        .enumerate()
        .flat_map(|(layer, (from, rules))| {
            rules.iter().enumerate().map(move |(index, rule)| RuleLine {
                id: RowRef(format!("{layer}.{index}")),
                outcome: outcome(rule.action),
                permission: rule.permission.clone(),
                pattern: rule.pattern.clone(),
                source: source(*from),
            })
        })
        .collect()
}

// Why: the window reads every decision it lists at once, so none is older.
#[must_use]
pub fn rows(open: Option<&SessionId>, read: &GovernanceRead) -> Rows {
    Rows {
        rules: rules(read),
        decisions: listed(open, &read.decisions),
        more: false,
        at: read.at,
    }
}
