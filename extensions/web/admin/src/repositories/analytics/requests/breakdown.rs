//! Per-dimension AI request rollups for the Models / Providers / Status tabs.
//!
//! Each takes a [`SubjectScope`] for the same reason the request log does:
//! these are aggregates over every user's traffic, narrowed to the caller's
//! visible users. One row per distinct model, provider, or status in the
//! window, carrying the same measures the KPI strip reports. Core counts an
//! error as a failed or rejected request, which is what
//! `view::is_error_status` paints.

use systemprompt::ai::repository::AiRequestDimension;

use crate::repositories::analytics::{ALL_GROUPS, request_filter};
use crate::repositories::scope::SubjectScope;
use crate::repositories::{AnalyticsRepository, RepoError};
use crate::util::time_range::TimeRange;

#[derive(Debug, Clone)]
pub struct BreakdownRow {
    pub key: String,
    pub requests: i64,
    pub error_count: i64,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub cost_microdollars: i64,
    pub p50_latency_ms: f64,
    pub p95_latency_ms: f64,
}

impl AnalyticsRepository {
    async fn breakdown(
        &self,
        range: TimeRange,
        scope: &SubjectScope,
        by: AiRequestDimension,
    ) -> Result<Vec<BreakdownRow>, RepoError> {
        let mut rows: Vec<BreakdownRow> = self
            .core
            .requests
            .aggregate(&request_filter(range, scope), Some(by), None, ALL_GROUPS)
            .await?
            .into_iter()
            .filter(|g| {
                !g.key.is_empty() && (g.key != "unrouted" || by == AiRequestDimension::Status)
            })
            .map(|g| BreakdownRow {
                key: g.key,
                requests: g.requests,
                error_count: g.errors,
                input_tokens: g.input_tokens,
                output_tokens: g.output_tokens,
                cost_microdollars: g.cost_microdollars,
                p50_latency_ms: g.p50_latency_ms.unwrap_or(0.0),
                p95_latency_ms: g.p95_latency_ms.unwrap_or(0.0),
            })
            .collect();
        rows.sort_by(|a, b| b.requests.cmp(&a.requests).then_with(|| a.key.cmp(&b.key)));
        Ok(rows)
    }

    pub async fn list_requests_by_model(
        &self,
        range: TimeRange,
        scope: &SubjectScope,
    ) -> Result<Vec<BreakdownRow>, RepoError> {
        self.breakdown(range, scope, AiRequestDimension::Model)
            .await
    }

    pub async fn list_requests_by_provider(
        &self,
        range: TimeRange,
        scope: &SubjectScope,
    ) -> Result<Vec<BreakdownRow>, RepoError> {
        self.breakdown(range, scope, AiRequestDimension::Provider)
            .await
    }

    pub async fn list_requests_by_status(
        &self,
        range: TimeRange,
        scope: &SubjectScope,
    ) -> Result<Vec<BreakdownRow>, RepoError> {
        self.breakdown(range, scope, AiRequestDimension::Status)
            .await
    }
}
