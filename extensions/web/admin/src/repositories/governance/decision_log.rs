//! The paged governance decision log: one row per evaluated tool call.
//!
//! Read from core's decision ledger. The default order (newest first, no
//! attention filter) pages in core; any other order or the attention filter
//! reads the window and pages here.

use chrono::{DateTime, Utc};
use systemprompt::governance::authz::{DecisionDimension, DecisionRow, DecisionTag};
use systemprompt::identifiers::{CallId, SessionId, UserId};

use super::{ALL_GROUPS, window_filter};
use crate::repositories::scope::SubjectScope;
use crate::repositories::{GovernanceRepository, RepoError};
use crate::util::time_range::TimeRange;

const HIGH_ENTROPY: &str = "secret detected: High-entropy token";

pub(super) fn needs_attention(row: &DecisionRow) -> bool {
    row.decision == DecisionTag::Deny
        || (row.decision == DecisionTag::Warn && !row.reason.starts_with(HIGH_ENTROPY))
}

fn log_row(row: DecisionRow) -> DecisionLogRow {
    DecisionLogRow {
        call_id: row
            .evaluated_rules
            .get("call_id")
            .and_then(serde_json::Value::as_str)
            .map(CallId::new),
        evidence: row.evaluated_rules.to_string(),
        id: row.id.to_string(),
        created_at: row.created_at,
        decision: row.decision.as_str().to_owned(),
        policy: row.policy,
        tool_name: row.tool_name,
        user_id: row.user_id,
        agent_scope: row.agent_scope,
        reason: row.reason,
        trace_id: row.trace_id.map(|t| t.to_string()),
        session_id: row.session_id,
    }
}

/// One evaluated call, as the decisions tab renders it.
#[derive(Debug, Clone)]
pub struct DecisionLogRow {
    pub id: String,
    pub created_at: DateTime<Utc>,
    pub decision: String,
    pub policy: String,
    pub tool_name: String,
    pub user_id: UserId,
    pub agent_scope: Option<String>,
    pub reason: String,
    pub trace_id: Option<String>,
    pub session_id: SessionId,
    pub call_id: Option<CallId>,
    pub evidence: String,
}

/// The KPI strip's numbers, over the same window and scope as the rows.
#[derive(Debug, Clone, Copy, Default)]
pub struct DecisionStats {
    pub evaluated: i64,
    // Why: the table counts calls, so the header must too, or the page
    // contradicts itself on screen.
    pub calls: i64,
    pub attention_calls: i64,
    pub allowed: i64,
    pub warned: i64,
    pub denied: i64,
    pub scope_denied: i64,
    pub secret_denied: i64,
    pub blocklist_denied: i64,
    pub rate_denied: i64,
    pub distinct_users: i64,
}

/// What the toolbar narrowed the log to.
#[derive(Debug, Clone, Default)]
pub struct DecisionFilter {
    pub policy: Option<String>,
    pub decision: Option<String>,
    pub search: Option<String>,
    // Why: narrow to calls that *contain* a deny or a warn. Distinct from
    // `decision`, which asks what the call's worst evaluation was — a call can
    // hold a warn and still end up allowed.
    pub attention: bool,
}

/// Column and direction the log is ordered by.
#[derive(Debug, Clone, Copy)]
pub struct DecisionSort {
    pub key: &'static str,
    pub ascending: bool,
}

impl Default for DecisionSort {
    fn default() -> Self {
        Self {
            key: "when",
            ascending: false,
        }
    }
}

impl GovernanceRepository {
    fn log_filter(
        range: TimeRange,
        scope: &SubjectScope,
        filter: &DecisionFilter,
    ) -> systemprompt::governance::authz::DecisionFilter {
        systemprompt::governance::authz::DecisionFilter {
            policy: filter.policy.clone(),
            decisions: filter
                .decision
                .as_deref()
                .and_then(|d| {
                    [
                        DecisionTag::Allow,
                        DecisionTag::Warn,
                        DecisionTag::Deny,
                        DecisionTag::Pending,
                    ]
                    .into_iter()
                    .find(|t| t.as_str() == d)
                })
                .map(|d| vec![d]),
            search: filter.search.clone(),
            ..window_filter(range, scope)
        }
    }

    pub async fn list_governance_decisions_paged(
        &self,
        range: TimeRange,
        scope: &SubjectScope,
        filter: &DecisionFilter,
        page: super::DecisionPage,
    ) -> Result<(Vec<DecisionLogRow>, i64), RepoError> {
        let core_filter = Self::log_filter(range, scope, filter);
        let decisions = &self.core.decisions;
        if !filter.attention && page.sort.key == "when" && !page.sort.ascending {
            let total = decisions.totals(&core_filter).await?.total;
            let rows = decisions
                .list(&core_filter, page.slice.limit, page.slice.offset)
                .await?;
            return Ok((rows.into_iter().map(log_row).collect(), total));
        }
        let mut rows: Vec<DecisionRow> = decisions
            .list(&core_filter, i64::MAX, 0)
            .await?
            .into_iter()
            .filter(|r| !filter.attention || needs_attention(r))
            .collect();
        let key = |r: &DecisionRow| match page.sort.key {
            "policy" => r.policy.clone(),
            "decision" => r.decision.as_str().to_owned(),
            "tool" => r.tool_name.clone(),
            "user" => r.user_id.to_string(),
            _ => String::new(),
        };
        rows.sort_by(|a, b| {
            let ord = if page.sort.ascending {
                key(a).cmp(&key(b))
            } else {
                key(b).cmp(&key(a))
            };
            let when = if page.sort.ascending {
                a.created_at.cmp(&b.created_at)
            } else {
                b.created_at.cmp(&a.created_at)
            };
            ord.then(when)
        });
        let total = i64::try_from(rows.len()).unwrap_or(i64::MAX);
        let page_rows = rows
            .into_iter()
            .skip(usize::try_from(page.slice.offset.max(0)).unwrap_or(usize::MAX))
            .take(usize::try_from(page.slice.limit.max(0)).unwrap_or(usize::MAX))
            .map(log_row)
            .collect();
        Ok((page_rows, total))
    }

    // Why: counting what the window actually holds means a chip appears because a
    // policy fired, and a producer nobody knew about announces itself.
    pub async fn list_decision_policy_counts(
        &self,
        range: TimeRange,
        scope: &SubjectScope,
    ) -> Result<Vec<PolicyCount>, RepoError> {
        let mut counts: Vec<PolicyCount> = self
            .core
            .decisions
            .aggregate(
                &window_filter(range, scope),
                Some(DecisionDimension::Policy),
                None,
                ALL_GROUPS,
            )
            .await?
            .into_iter()
            .map(|p| PolicyCount {
                policy: p.key,
                total: p.total,
                denied: p.denied,
                warned: p.warned,
            })
            .collect();
        counts.sort_by(|a, b| {
            (b.denied + b.warned)
                .cmp(&(a.denied + a.warned))
                .then(b.total.cmp(&a.total))
                .then_with(|| a.policy.cmp(&b.policy))
        });
        Ok(counts)
    }

    // Why: built from the window rather than from a fixed list, so a policy
    // that stops firing stops being offered as a filter.
    pub async fn list_decision_policies(
        &self,
        range: TimeRange,
        scope: &SubjectScope,
    ) -> Result<Vec<String>, RepoError> {
        let mut policies = self
            .core
            .decisions
            .aggregate(
                &window_filter(range, scope),
                Some(DecisionDimension::Policy),
                None,
                ALL_GROUPS,
            )
            .await?;
        policies.sort_by(|a, b| b.total.cmp(&a.total).then_with(|| a.key.cmp(&b.key)));
        Ok(policies.into_iter().map(|p| p.key).collect())
    }
}


/// One policy's showing in the window, for the chip strip.
#[derive(Debug, Clone)]
pub struct PolicyCount {
    pub policy: String,
    pub total: i64,
    pub denied: i64,
    pub warned: i64,
}
