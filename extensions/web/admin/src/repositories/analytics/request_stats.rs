//! Aggregated request statistics for the Inference Requests page, read
//! through core's request and decision analytics.
//!
//! Three helpers:
//! - [`get_request_stats`] — overall KPI strip (rate / latency percentiles /
//!   cost / error rate / pre-flight deny rate over a `TimeRange`).
//! - [`list_latency_histogram`] — bucketed at fixed bin edges.
//! - [`list_request_timeseries`] — 24-bucket traffic / error / cost series.

use serde::Serialize;
use systemprompt::ai::repository::AiRequestDimension;
use systemprompt::governance::authz::{DecisionDimension, DecisionFilter, DecisionTag};
use systemprompt::identifiers::SessionId;

use super::request_filter;
use crate::repositories::scope::SubjectScope;
use crate::repositories::{AnalyticsRepository, RepoError};
use crate::util::time_range::TimeRange;

pub const LATENCY_BIN_EDGES_MS: [f64; 8] =
    [50.0, 100.0, 250.0, 500.0, 1000.0, 2500.0, 5000.0, 10_000.0];

#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct RequestStats {
    pub total: i64,
    pub error_count: i64,
    pub requests_per_minute: f64,
    pub p50_latency_ms: f64,
    pub p95_latency_ms: f64,
    pub p99_latency_ms: f64,
    pub total_cost_microdollars: i64,
    pub error_rate: f64,
    pub denied_session_count: i64,
    pub denied_session_rate: f64,
}

impl AnalyticsRepository {
    pub async fn get_request_stats(
        &self,
        range: TimeRange,
        scope: &SubjectScope,
    ) -> Result<RequestStats, RepoError> {
        let filter = request_filter(range, scope);
        let totals = self.core.requests.totals(&filter).await?;
        let sessions: Vec<SessionId> = self
            .core
            .requests
            .aggregate(
                &filter,
                Some(AiRequestDimension::Session),
                None,
                ALL_SESSIONS,
            )
            .await?
            .into_iter()
            .filter(|g| !g.key.is_empty())
            .map(|g| SessionId::new(g.key))
            .collect();
        let denied_sessions = if sessions.is_empty() {
            0
        } else {
            let denied = DecisionFilter {
                session_ids: Some(sessions),
                decisions: Some(vec![DecisionTag::Deny]),
                ..DecisionFilter::default()
            };
            i64::try_from(
                self.core
                    .decisions
                    .aggregate(
                        &denied,
                        Some(DecisionDimension::Session),
                        None,
                        ALL_SESSIONS,
                    )
                    .await?
                    .len(),
            )
            .unwrap_or(i64::MAX)
        };

        let elapsed_minutes = (range.to - range.from).num_seconds() as f64 / 60.0;
        let ratio = |part: i64, whole: i64| {
            if whole > 0 {
                part as f64 / whole as f64
            } else {
                0.0
            }
        };
        Ok(RequestStats {
            total: totals.requests,
            error_count: totals.errors,
            requests_per_minute: if elapsed_minutes > 0.0 {
                totals.requests as f64 / elapsed_minutes
            } else {
                0.0
            },
            p50_latency_ms: totals.p50_latency_ms.unwrap_or(0.0),
            p95_latency_ms: totals.p95_latency_ms.unwrap_or(0.0),
            p99_latency_ms: totals.p99_latency_ms.unwrap_or(0.0),
            total_cost_microdollars: totals.cost_microdollars,
            error_rate: ratio(totals.errors, totals.requests),
            denied_session_count: denied_sessions,
            denied_session_rate: ratio(denied_sessions, totals.distinct_sessions),
        })
    }

    pub async fn list_latency_histogram(
        &self,
        range: TimeRange,
        scope: &SubjectScope,
    ) -> Result<Vec<LatencyBucket>, RepoError> {
        let edges = &LATENCY_BIN_EDGES_MS;
        let by_bucket: std::collections::HashMap<i32, i64> = self
            .core
            .requests
            .latency_histogram(&request_filter(range, scope), edges)
            .await?
            .into_iter()
            .map(|b| (b.bucket, b.count))
            .collect();

        let mut out = Vec::with_capacity(edges.len() + 1);
        for (i, &edge) in edges.iter().enumerate() {
            let bucket = (i + 1) as i32;
            let prev = if i == 0 { 0.0 } else { edges[i - 1] };
            let label = format!("{}–{}", format_ms(prev), format_ms(edge));
            out.push(LatencyBucket {
                label,
                upper_bound_ms: Some(edge),
                count: by_bucket.get(&bucket).copied().unwrap_or(0),
            });
        }
        let last_bucket = (edges.len() + 1) as i32;
        out.push(LatencyBucket {
            label: format!("{}+", format_ms(edges[edges.len() - 1])),
            upper_bound_ms: None,
            count: by_bucket.get(&last_bucket).copied().unwrap_or(0),
        });
        Ok(out)
    }

    pub async fn list_request_timeseries(
        &self,
        range: TimeRange,
        scope: &SubjectScope,
    ) -> Result<Vec<TimeBucket>, RepoError> {
        Ok(self
            .core
            .requests
            .split_series(&request_filter(range, scope), TIME_BUCKETS)
            .await?
            .into_iter()
            .zip(0..)
            .map(|(p, bucket_index)| TimeBucket {
                bucket_index,
                bucket_start: p.bucket_start,
                requests: p.requests,
                errors: p.errors,
                cost_microdollars: p.cost_microdollars,
            })
            .collect())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct LatencyBucket {
    pub label: String,
    pub upper_bound_ms: Option<f64>,
    pub count: i64,
}

fn format_ms(v: f64) -> String {
    if v >= 1000.0 {
        format!("{}s", v as i64 / 1000)
    } else {
        format!("{}ms", v as i64)
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct TimeBucket {
    pub bucket_index: i32,
    pub bucket_start: chrono::DateTime<chrono::Utc>,
    pub requests: i64,
    pub errors: i64,
    pub cost_microdollars: i64,
}

const TIME_BUCKETS: i32 = 24;
const ALL_SESSIONS: i64 = 100_000;

impl AnalyticsRepository {
    #[cfg(feature = "gateway")]
    pub async fn count_requests_in_range(&self, range: TimeRange) -> Result<i64, RepoError> {
        Ok(self
            .core
            .requests
            .totals(&request_filter(range, &SubjectScope::All))
            .await?
            .requests)
    }
}
