//! The decision log's KPI strip, counted over the window rather than the page.

use std::collections::{HashMap, HashSet};

use systemprompt::governance::authz::{DecisionDimension, DecisionTag};

use super::decision_log::{DecisionStats, needs_attention};
use super::{ALL_GROUPS, window_filter};
use crate::repositories::scope::SubjectScope;
use crate::repositories::{GovernanceRepository, RepoError};
use crate::util::time_range::TimeRange;

impl GovernanceRepository {
    // Why: the four per-policy counts are the four synchronous chain stages, named
    // as the policy writes them. They are counted over the window rather than
    // derived from the page of rows because the deny rate is a property of the
    // window.
    pub async fn get_decision_stats(
        &self,
        range: TimeRange,
        scope: &SubjectScope,
    ) -> Result<DecisionStats, RepoError> {
        let filter = window_filter(range, scope);
        let decisions = &self.core.decisions;
        let totals = decisions.totals(&filter).await?;
        let denied_by: HashMap<String, i64> = decisions
            .aggregate(&filter, Some(DecisionDimension::Policy), None, ALL_GROUPS)
            .await?
            .into_iter()
            .map(|p| (p.key, p.denied))
            .collect();
        let traces = decisions
            .aggregate(&filter, Some(DecisionDimension::Trace), None, ALL_GROUPS)
            .await?;
        let calls = traces
            .iter()
            .map(|t| if t.key.is_empty() { t.total } else { 1 })
            .sum();
        let attention_filter = systemprompt::governance::authz::DecisionFilter {
            decisions: Some(vec![DecisionTag::Deny, DecisionTag::Warn]),
            ..filter
        };
        let attention: HashSet<String> = decisions
            .list(&attention_filter, i64::MAX, 0)
            .await?
            .iter()
            .filter(|r| needs_attention(r))
            .map(|r| {
                let marker = r
                    .reason
                    .split_once("fingerprint:")
                    .map_or(r.reason.as_str(), |(_, rest)| {
                        rest.get(..64).unwrap_or(rest)
                    });
                format!("{}:{}:{}:{marker}", r.user_id, r.session_id, r.policy)
            })
            .collect();
        let denied = |policy: &str| denied_by.get(policy).copied().unwrap_or(0);
        Ok(DecisionStats {
            evaluated: totals.total,
            calls,
            attention_calls: i64::try_from(attention.len()).unwrap_or(i64::MAX),
            allowed: totals.allowed,
            warned: totals.warned,
            denied: totals.denied,
            scope_denied: totals.scope_denied,
            secret_denied: totals.secret_denied,
            blocklist_denied: denied("tool_blocklist"),
            rate_denied: denied("rate_limit"),
            distinct_users: totals.distinct_users,
        })
    }
}
