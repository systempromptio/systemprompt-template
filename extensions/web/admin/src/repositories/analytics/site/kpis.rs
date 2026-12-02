//! Headline figures for the dashboard's KPI strip.
//!
//! The token total here must match the profile pane's exactly. The canonical
//! definition, and why it is what it is, lives in
//! [`crate::repositories::users::usage`]; the two are pinned together by
//! `tests/integration/admin-core/src/usage_reconciliation.rs`.

use chrono::{Duration, Utc};
use systemprompt::ai::repository::AiRequestFilter;

use super::SiteScope;
use crate::repositories::{AnalyticsRepository, RepoError};
use crate::util::time_range::TimeRange;

#[derive(Debug, Default, Clone, Copy)]
pub struct SiteKpis {
    pub total_requests: i64,
    pub error_count: i64,
    pub total_cost_microdollars: i64,
    pub total_tokens: i64,
    // Why: reasoning is billed inside `output_tokens` and inside
    // `tokens_used`; it is reported beside them as a share, never added.
    pub reasoning_tokens: i64,
    pub output_tokens: i64,
    pub active_users: i64,
    // Why: Distinct users with at least one request in the trailing 7 days —
    // computed against `NOW()` regardless of the picked window, and labeled
    // that way on the page.
    pub weekly_active_users: i64,
    // Why: The same aggregates over the immediately preceding window of equal
    // width (`[from - (to-from), from)`).
    pub prev_total_requests: i64,
    pub prev_error_count: i64,
    pub prev_total_cost_microdollars: i64,
    pub prev_total_tokens: i64,
    pub prev_active_users: i64,
    // Why: WAU for the prior trailing week (`NOW()-14d .. NOW()-7d`), anchored to
    // the same `NOW()` as `weekly_active_users`.
    pub prev_weekly_active_users: i64,
}

impl AnalyticsRepository {
    pub async fn get_site_kpis(
        &self,
        range: TimeRange,
        scope: &SiteScope,
    ) -> Result<SiteKpis, RepoError> {
        // Why: the previous window's edge is computed here so the two windows
        // are guaranteed the same width to the microsecond.
        let prev_from = range.from - (range.to - range.from);
        let now = Utc::now();
        let window = |from, to| AiRequestFilter {
            since: Some(from),
            until: Some(to),
            ..scope.request_filter(range)
        };
        let requests = &self.core.requests;
        let windows = [
            window(range.from, range.to),
            window(prev_from, range.from),
            window(now - Duration::days(7), now),
            window(now - Duration::days(14), now - Duration::days(7)),
        ];
        let (cur, prev, week, prev_week) = tokio::try_join!(
            requests.totals(&windows[0]),
            requests.totals(&windows[1]),
            requests.totals(&windows[2]),
            requests.totals(&windows[3]),
        )?;
        Ok(SiteKpis {
            total_requests: cur.requests,
            error_count: cur.errors,
            total_cost_microdollars: cur.cost_microdollars,
            total_tokens: cur.total_tokens,
            reasoning_tokens: cur.reasoning_tokens,
            output_tokens: cur.output_tokens,
            active_users: cur.distinct_users,
            weekly_active_users: week.distinct_users,
            prev_total_requests: prev.requests,
            prev_error_count: prev.errors,
            prev_total_cost_microdollars: prev.cost_microdollars,
            prev_total_tokens: prev.total_tokens,
            prev_active_users: prev.distinct_users,
            prev_weekly_active_users: prev_week.distinct_users,
        })
    }

    pub async fn get_permission_grant_stats(
        &self,
        range: TimeRange,
        scope: &SiteScope,
    ) -> Result<PermissionGrantStats, sqlx::Error> {
        let row = sqlx::query!(
            r#"
        SELECT
            COUNT(*)::BIGINT AS "requests!",
            COUNT(*) FILTER (WHERE EXISTS (
                SELECT 1 FROM plugin_usage_events g
                WHERE g.session_id = p.session_id
                  AND g.event_type IN ('PostToolUse', 'PostToolUseFailure')
                  AND g.tool_name IS NOT DISTINCT FROM p.tool_name
                  AND g.created_at >= p.created_at
                  AND (p.next_request_at IS NULL OR g.created_at < p.next_request_at)
            ))::BIGINT AS "granted!"
        FROM (
            SELECT e.*,
                   LEAD(e.created_at) OVER (
                       PARTITION BY e.session_id, e.tool_name ORDER BY e.created_at
                   ) AS next_request_at
            FROM plugin_usage_events e
            WHERE e.event_type = 'PermissionRequest'
        ) p
        WHERE p.created_at >= $1 AND p.created_at < $2
          AND ($3::TEXT[] IS NULL OR p.user_id = ANY($3))
          AND ($4::TEXT IS NULL OR p.user_id = $4)
        "#,
            range.from,
            range.to,
            scope.scope.as_sql(),
            scope.user_id_str(),
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(PermissionGrantStats {
            requests: row.requests,
            granted: row.granted,
        })
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct PermissionGrantStats {
    pub requests: i64,
    // Why: Each request owns the interval up to its own successor, so a
    // re-prompted identical call is attributed to its own request rather than
    // to an earlier one. Still an observable proxy: the hook stream reports
    // that a tool ran, not that a human clicked allow.
    pub granted: i64,
}
