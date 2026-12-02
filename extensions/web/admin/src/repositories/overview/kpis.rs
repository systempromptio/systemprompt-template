//! The seven headline figures of the overview, and the same seven over the
//! immediately preceding window of equal width.
//!
//! `errors` and `denied` do not overlap, and both name a status rather than
//! excluding a list of them. A denial is a request the gateway refused before
//! routing (`rejected`); an error is one that was routed and failed
//! (`failed`). Naming the status positively is what lets each tile link to the
//! request log filtered by exactly the rows it counted — and it is why a
//! legacy status nobody writes any more cannot silently inflate the error
//! rate, which excluding a list of "healthy" statuses does.

use chrono::{DateTime, Utc};
use systemprompt::ai::repository::{AiRequestDimension, AiRequestFilter};

use crate::repositories::{OverviewRepository, RepoError};
use crate::util::time_range::TimeRange;

/// Both windows of the KPI strip. `prev_*` covers `[from - width, from)`.
#[derive(Debug, Default, Clone, Copy)]
pub struct OverviewKpis {
    pub requests: i64,
    pub prev_requests: i64,
    pub cost_microdollars: i64,
    pub prev_cost_microdollars: i64,
    pub active_users: i64,
    pub prev_active_users: i64,
    pub p50_latency_ms: i64,
    pub prev_p50_latency_ms: i64,
    pub p95_latency_ms: i64,
    pub prev_p95_latency_ms: i64,
    pub errors: i64,
    pub prev_errors: i64,
    pub denied: i64,
    pub prev_denied: i64,
}

impl OverviewKpis {
    // Why: tenths of a percent rather than a float, so the tile and its delta
    // are derived from one integer and cannot round apart.
    #[must_use]
    pub const fn error_rate_tenths(&self) -> i64 {
        rate_tenths(self.errors, self.requests)
    }

    #[must_use]
    pub const fn prev_error_rate_tenths(&self) -> i64 {
        rate_tenths(self.prev_errors, self.prev_requests)
    }
}

// Why: an empty window has no rate rather than a rate of zero, and the caller
// renders that as an em dash. Zero would claim a measurement nobody took.
const fn rate_tenths(part: i64, whole: i64) -> i64 {
    if whole <= 0 {
        return 0;
    }
    (part * 1000) / whole
}

struct Window {
    requests: i64,
    cost: i64,
    users: i64,
    p50: i64,
    p95: i64,
    errors: i64,
    denied: i64,
}

impl OverviewRepository {
    async fn window(&self, from: DateTime<Utc>, to: DateTime<Utc>) -> Result<Window, RepoError> {
        let filter = AiRequestFilter {
            since: Some(from),
            until: Some(to),
            production_only: true,
            ..AiRequestFilter::default()
        };
        let requests = &self.core.requests;
        let (totals, statuses) = tokio::try_join!(
            requests.totals(&filter),
            requests.aggregate(&filter, Some(AiRequestDimension::Status), None, 10),
        )?;
        let status = |s: &str| {
            statuses
                .iter()
                .find(|g| g.key == s)
                .map_or(0, |g| g.requests)
        };
        Ok(Window {
            requests: totals.requests,
            cost: totals.cost_microdollars,
            users: totals.distinct_users,
            p50: totals.p50_latency_ms.unwrap_or(0.0) as i64,
            p95: totals.p95_latency_ms.unwrap_or(0.0) as i64,
            errors: status("failed"),
            denied: status("rejected"),
        })
    }

    pub async fn get_overview_kpis(&self, range: TimeRange) -> Result<OverviewKpis, RepoError> {
        // Why: the previous window's edge is computed here so the two windows are
        // the same width to the microsecond.
        let prev_from = range.from - (range.to - range.from);
        let (now, prev) = tokio::try_join!(
            self.window(range.from, range.to),
            self.window(prev_from, range.from),
        )?;
        Ok(OverviewKpis {
            requests: now.requests,
            prev_requests: prev.requests,
            cost_microdollars: now.cost,
            prev_cost_microdollars: prev.cost,
            active_users: now.users,
            prev_active_users: prev.users,
            p50_latency_ms: now.p50,
            prev_p50_latency_ms: prev.p50,
            p95_latency_ms: now.p95,
            prev_p95_latency_ms: prev.p95,
            errors: now.errors,
            prev_errors: prev.errors,
            denied: now.denied,
            prev_denied: prev.denied,
        })
    }
}
