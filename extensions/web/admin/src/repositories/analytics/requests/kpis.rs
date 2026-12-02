//! The decision-relevant totals above the request log.
//!
//! Deliberately computed over the *filtered* set rather than the raw window:
//! the numbers name what the table below them holds, so narrowing to one model
//! or one project moves them. `unattributed` is an explicit column rather than
//! a silently dropped row — a request from someone `user_scope_defaults` has
//! no primary group or project for still counts, and says so.

use std::collections::HashSet;

use systemprompt::governance::authz::{DecisionDimension, DecisionFilter, DecisionTag};
use systemprompt::identifiers::{AiRequestId, SessionId};
use systemprompt::traits::RequestStatus;

use super::RequestFilter;
use crate::repositories::analytics::ALL_GROUPS;
use crate::repositories::{AnalyticsRepository, RepoError};
use crate::util::time_range::TimeRange;

/// Window totals for the request log, over the same predicate the list uses.
#[derive(Debug, Clone, Copy, Default)]
pub struct RequestKpis {
    pub total: i64,
    pub failed: i64,
    pub rejected: i64,
    pub cost_microdollars: i64,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub p50_latency_ms: f64,
    pub p95_latency_ms: f64,
    pub tool_calls: i64,
    pub denied: i64,
    pub unattributed: i64,
}

// Why: Postgres' `percentile_cont`: linear interpolation between the two
// ranks either side of the fraction, so the tile reads as it always has.
fn percentile_cont(sorted: &[f64], fraction: f64) -> f64 {
    let Some(last) = sorted.len().checked_sub(1) else {
        return 0.0;
    };
    let position = fraction * last as f64;
    let lower = position.floor() as usize;
    let upper = position.ceil() as usize;
    let (Some(lo), Some(hi)) = (sorted.get(lower), sorted.get(upper)) else {
        return 0.0;
    };
    lo + (hi - lo) * (position - lower as f64)
}

impl AnalyticsRepository {
    pub async fn get_request_kpis(
        &self,
        filter: &RequestFilter,
        range: TimeRange,
    ) -> Result<RequestKpis, RepoError> {
        let attribution = self.attributions().await?;
        let rows = self.matching_requests(filter, range, &attribution).await?;
        let mut kpis = RequestKpis {
            total: i64::try_from(rows.len()).unwrap_or(i64::MAX),
            ..RequestKpis::default()
        };
        let mut latencies: Vec<f64> = Vec::with_capacity(rows.len());
        let mut sessions: HashSet<SessionId> = HashSet::new();
        for r in &rows {
            kpis.failed += i64::from(r.status == RequestStatus::Failed);
            kpis.rejected += i64::from(r.status == RequestStatus::Rejected);
            kpis.cost_microdollars += r.cost_microdollars;
            kpis.input_tokens += i64::from(r.input_tokens.unwrap_or(0));
            kpis.output_tokens += i64::from(r.output_tokens.unwrap_or(0));
            latencies.extend(r.latency_ms.map(f64::from));
            sessions.extend(r.session_id.clone());
            let placed = attribution
                .get(r.user_id.as_str())
                .is_some_and(|a| a.group_id.is_some() || a.project_id.is_some());
            kpis.unattributed += i64::from(!placed);
        }
        latencies.sort_by(f64::total_cmp);
        kpis.p50_latency_ms = percentile_cont(&latencies, 0.5);
        kpis.p95_latency_ms = percentile_cont(&latencies, 0.95);
        let ids: Vec<AiRequestId> = rows.iter().map(|r| r.id.clone()).collect();
        kpis.tool_calls = self
            .core
            .ai_requests
            .count_children_for_requests(&ids)
            .await?
            .iter()
            .map(|c| c.tool_calls)
            .sum();
        if !sessions.is_empty() {
            let denied = DecisionFilter {
                session_ids: Some(sessions.into_iter().collect()),
                decisions: Some(vec![DecisionTag::Deny]),
                ..DecisionFilter::default()
            };
            let denied: HashSet<String> = self
                .core
                .decisions
                .aggregate(&denied, Some(DecisionDimension::Session), None, ALL_GROUPS)
                .await?
                .into_iter()
                .map(|g| g.key)
                .collect();
            kpis.denied = i64::try_from(
                rows.iter()
                    .filter(|r| {
                        r.session_id
                            .as_ref()
                            .is_some_and(|s| denied.contains(s.as_str()))
                    })
                    .count(),
            )
            .unwrap_or(i64::MAX);
        }
        Ok(kpis)
    }
}
