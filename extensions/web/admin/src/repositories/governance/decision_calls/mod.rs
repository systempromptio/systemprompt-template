//! The paged governance log, one row per governed *call* rather than per policy
//! evaluation.
//!
//! `governance_decisions` is written by three independent producers — the
//! gateway prompt gate, the authz webhook in this fork, and core's authz audit
//! sink — and all three record against the same `trace_id`. Read a row at a
//! time, one request is three near-identical lines and the log is unreadable;
//! read a trace at a time, it is one line that says what was asked, what each
//! producer decided, and whether anything objected. Grouping is therefore the
//! page's job, not a nicety.
//!
//! Rows written before core carried `trace_id` group on their own id instead,
//! so they appear as honest calls of one evaluation. `session_id` is
//! deliberately *not* a fallback key: the gateway gate and the authz webhook do
//! not agree on what a session is, which is the overloading `trace_id` was
//! added to end.
//!
//! [`super::decision_log`] keeps the flat, row-per-evaluation query. It is not
//! dead: the CSV export serves it, because an evidence export wants every
//! evaluation while the console wants the summary.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use sqlx::types::Json;
use systemprompt::governance::authz::{DecisionFilter as CoreDecisionFilter, DecisionRow};
use systemprompt::identifiers::UserId;

use super::decision_log::DecisionFilter;
use crate::repositories::scope::SubjectScope;
use crate::repositories::{GovernanceRepository, RepoError};
use crate::util::time_range::TimeRange;

/// One policy evaluation within a call.
#[derive(Debug, Clone, Deserialize)]
pub struct ChainEvaluation {
    pub id: String,
    pub policy: String,
    pub decision: String,
    pub reason: String,
    pub tool_name: String,
    pub entity_type: Option<String>,
}

/// One governed call: every evaluation that shared its trace, as a single row.
#[derive(Debug, Clone)]
pub struct DecisionCallRow {
    pub call_key: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: DateTime<Utc>,
    pub eval_count: i64,
    pub deny_count: i64,
    pub warn_count: i64,
    // Why: `MIN(user_id)` over the group. All three producers write the calling
    // identity, so a trace has one caller; if that ever stopped being true the
    // group would show one of them and hide the rest.
    pub user_id: UserId,
    pub user_label: String,
    pub trace_id: Option<String>,
    pub worst_id: String,
    pub worst_decision: String,
    pub worst_policy: String,
    pub worst_reason: String,
    pub worst_tool: String,
    pub worst_entity_type: Option<String>,
    pub agent_scope: Option<String>,
    pub chain: Json<Vec<ChainEvaluation>>,
}

// Why: the most evaluations one window is folded from; core lists them newest
// first, so a window past it loses its oldest calls.
const DECISION_CAP: i64 = 50_000;

const SECRET_NOISE: &str = "secret detected: High-entropy token";

const fn severity(decision: &str) -> u8 {
    match decision.as_bytes() {
        b"deny" => 3,
        b"warn" => 2,
        b"allow" => 1,
        _ => 0,
    }
}

fn actionable(d: &DecisionRow) -> bool {
    let decision = d.decision.as_str();
    decision == "deny" || (decision == "warn" && !d.reason.starts_with(SECRET_NOISE))
}

// Why: in attention mode an actionable evaluation groups with its repeats —
// same person, session, policy and finding — so one leak reads as one row.
fn call_key(d: &DecisionRow, attention: bool) -> String {
    if attention && actionable(d) {
        let finding = d
            .reason
            .split_once("fingerprint:")
            .map_or(d.reason.as_str(), |(_, rest)| {
                rest.get(..64).unwrap_or(rest)
            });
        let digest = Sha256::digest(format!(
            "{}:{}:{}:{finding}",
            d.user_id, d.session_id, d.policy
        ));
        return format!("review:{}", hex::encode(digest));
    }
    d.trace_id
        .as_ref()
        .map(ToString::to_string)
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| d.id.to_string())
}

fn fold_call(call_key: String, mut members: Vec<DecisionRow>) -> Option<(u8, DecisionCallRow)> {
    members.sort_by(|a, b| {
        a.created_at
            .cmp(&b.created_at)
            .then_with(|| a.id.as_str().cmp(b.id.as_str()))
    });
    let worst = members.iter().max_by(|a, b| {
        severity(a.decision.as_str())
            .cmp(&severity(b.decision.as_str()))
            .then_with(|| b.created_at.cmp(&a.created_at))
            .then_with(|| b.id.as_str().cmp(a.id.as_str()))
    })?;
    let entity = |d: &DecisionRow| {
        d.evaluated_rules
            .get("entity_type")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
    };
    let count = |tag: &str| {
        i64::try_from(
            members
                .iter()
                .filter(|d| d.decision.as_str() == tag)
                .count(),
        )
        .unwrap_or(i64::MAX)
    };
    let user_id = members
        .iter()
        .map(|d| d.user_id.clone())
        .min_by(|a, b| a.as_str().cmp(b.as_str()))?;
    let row = DecisionCallRow {
        started_at: members.first()?.created_at,
        ended_at: members.last()?.created_at,
        eval_count: i64::try_from(members.len()).unwrap_or(i64::MAX),
        deny_count: count("deny"),
        warn_count: count("warn"),
        user_label: user_id.to_string(),
        user_id,
        trace_id: members
            .iter()
            .filter_map(|d| d.trace_id.as_ref().map(ToString::to_string))
            .max(),
        worst_id: worst.id.to_string(),
        worst_decision: worst.decision.as_str().to_owned(),
        worst_policy: worst.policy.clone(),
        worst_reason: worst.reason.clone(),
        worst_tool: worst.tool_name.clone(),
        worst_entity_type: entity(worst),
        agent_scope: worst.agent_scope.clone(),
        chain: Json(
            members
                .iter()
                .map(|d| ChainEvaluation {
                    id: d.id.to_string(),
                    policy: d.policy.clone(),
                    decision: d.decision.as_str().to_owned(),
                    reason: d.reason.clone(),
                    tool_name: d.tool_name.clone(),
                    entity_type: entity(d),
                })
                .collect(),
        ),
        call_key,
    };
    Some((severity(&row.worst_decision), row))
}

impl GovernanceRepository {
    // Why: calls in the window, newest first, and how many the filter selected.
    // The filter selects a call that *contains* a matching evaluation and still
    // returns the whole chain, so narrowing to one policy shows the call that
    // policy ran in rather than a fragment of it. Page and total come from one
    // fold, so they cannot disagree.
    pub async fn list_decision_calls_paged(
        &self,
        range: TimeRange,
        scope: &SubjectScope,
        filter: &DecisionFilter,
        page: super::DecisionPage,
    ) -> Result<(Vec<DecisionCallRow>, i64), RepoError> {
        let window = CoreDecisionFilter {
            since: Some(range.from),
            until: Some(range.to),
            user_ids: scope.user_ids(),
            ..CoreDecisionFilter::default()
        };
        let mut groups: HashMap<String, Vec<DecisionRow>> = HashMap::new();
        for d in self.core.decisions.list(&window, DECISION_CAP, 0).await? {
            groups
                .entry(call_key(&d, filter.attention))
                .or_default()
                .push(d);
        }
        let search = filter.search.as_deref().map(str::to_lowercase);
        let contains = |hay: &str, needle: &str| hay.to_lowercase().contains(needle);
        groups.retain(|key, members| {
            let matched = members.iter().any(|d| {
                filter.policy.as_deref().is_none_or(|p| d.policy == p)
                    && filter
                        .decision
                        .as_deref()
                        .is_none_or(|x| d.decision.as_str() == x)
                    && search.as_deref().is_none_or(|s| {
                        contains(&d.tool_name, s)
                            || contains(d.user_id.as_str(), s)
                            || contains(&d.reason, s)
                            || contains(key, s)
                    })
            });
            matched && (!filter.attention || members.iter().any(actionable))
        });
        let total = i64::try_from(groups.len()).unwrap_or(i64::MAX);

        let mut rows: Vec<(u8, DecisionCallRow)> = groups
            .into_iter()
            .filter_map(|(call_key, members)| fold_call(call_key, members))
            .collect();

        rows.sort_by(|(sev_a, a), (sev_b, b)| {
            let primary = match page.sort.key {
                "policy" => a.worst_policy.cmp(&b.worst_policy),
                "decision" => sev_a.cmp(sev_b),
                "tool" => a.worst_tool.cmp(&b.worst_tool),
                "user" => a.user_id.as_str().cmp(b.user_id.as_str()),
                _ => a.ended_at.cmp(&b.ended_at),
            };
            let primary = if page.sort.ascending {
                primary
            } else {
                primary.reverse()
            };
            primary
                .then_with(|| b.ended_at.cmp(&a.ended_at))
                .then_with(|| b.call_key.cmp(&a.call_key))
        });
        let mut rows: Vec<DecisionCallRow> = rows
            .into_iter()
            .map(|(_, row)| row)
            .skip(usize::try_from(page.slice.offset).unwrap_or(0))
            .take(usize::try_from(page.slice.limit).unwrap_or(0))
            .collect();
        let ids: Vec<UserId> = rows.iter().map(|r| r.user_id.clone()).collect();
        let labels = self.core.display_names(&ids).await?;
        for row in &mut rows {
            if let Some(label) = labels.get(&row.user_id) {
                row.user_label.clone_from(label);
            }
        }
        Ok((rows, total))
    }
}
