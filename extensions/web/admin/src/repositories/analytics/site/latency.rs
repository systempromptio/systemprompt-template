//! Latency-bucketed request split: the honest stand-in for "fast/slow
//! request pools", which this platform does not have.
//!
//! The threshold defaults to 5000 ms — one of the request page's histogram
//! bin edges, so the default split and that histogram can never disagree —
//! and is caller-configurable (`?slo_ms=`) so an SLO target other than 5s can
//! be reported against without a deploy. It is never derived from
//! percentiles, so period-over-period comparisons keep their meaning. Untimed
//! requests (NULL latency) are surfaced, not hidden.


use crate::util::time_range::TimeRange;

use super::SiteScope;
use crate::repositories::{AnalyticsRepository, RepoError};

// Why: Default boundary between "fast" and "slow", in milliseconds. Matches
// the 5s bin edge in `analytics::request_stats::LATENCY_BIN_EDGES_MS`.
pub const FAST_THRESHOLD_MS: i64 = 5_000;

// Why: a caller-supplied SLO is clamped rather than rejected — an edited URL
// shows the nearest sane threshold, not an error page. The floor keeps the
// split from declaring every request slow; the ceiling keeps it meaningful.
pub fn resolve_slo_ms(requested: Option<i32>) -> i32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "FAST_THRESHOLD_MS is a 5_000 literal, well inside i32"
    )]
    const DEFAULT: i32 = FAST_THRESHOLD_MS as i32;
    requested.map_or(DEFAULT, |ms| ms.clamp(500, 60_000))
}

#[derive(Debug, Default, Clone, Copy)]
pub struct LatencySplit {
    pub fast: i64,
    pub slow: i64,
    pub untimed: i64,
    pub threshold_ms: i32,
    pub p50_ms: f64,
    pub p95_ms: f64,
}

impl AnalyticsRepository {
    pub async fn get_latency_split(
        &self,
        range: TimeRange,
        scope: &SiteScope,
        threshold_ms: i32,
    ) -> Result<LatencySplit, RepoError> {
        let filter = scope.request_filter(range);
        let totals = self.core.requests.totals(&filter).await?;
        let buckets = self
            .core
            .requests
            .latency_histogram(&filter, &[f64::from(threshold_ms)])
            .await?;
        let in_bucket = |n: i32| {
            buckets
                .iter()
                .filter(|b| b.bucket == n)
                .map(|b| b.count)
                .sum::<i64>()
        };
        let (fast, slow) = (in_bucket(0), in_bucket(1));
        Ok(LatencySplit {
            fast,
            slow,
            untimed: totals.requests - fast - slow,
            threshold_ms,
            p50_ms: totals.p50_latency_ms.unwrap_or(0.0),
            p95_ms: totals.p95_latency_ms.unwrap_or(0.0),
        })
    }
}
