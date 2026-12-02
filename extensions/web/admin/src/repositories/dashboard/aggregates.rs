//! Headline activity counters for the dashboard: the template's
//! `user_activity` merged with core's tool-execution analytics.

use std::collections::HashSet;

use chrono::{DateTime, Duration, Utc};
use systemprompt::identifiers::UserId;
use systemprompt::mcp::repository::{ToolExecutionDimension, ToolExecutionFilter};
use systemprompt::models::analytics::TimeBucket;

use crate::repositories::{DashboardRepository, RepoError};
use crate::types::{ActivityStats, TimeSeriesBucket};

impl DashboardRepository {
    pub async fn get_activity_stats(&self) -> Result<ActivityStats, RepoError> {
        let row = sqlx::query!(
            r#"SELECT
            COALESCE(COUNT(*) FILTER (WHERE created_at >= CURRENT_DATE), 0)::BIGINT AS "events_today!",
            COALESCE(COUNT(*) FILTER (WHERE created_at >= DATE_TRUNC('week', CURRENT_DATE)), 0)::BIGINT AS "events_this_week!",
            COALESCE(COUNT(*) FILTER (WHERE category = 'marketplace_edit'), 0)::BIGINT AS "total_edits!",
            COALESCE(COUNT(*) FILTER (WHERE category = 'login'), 0)::BIGINT AS "total_logins!"
        FROM user_activity"#,
        )
        .fetch_one(&self.pool)
        .await?;
        let tools = self
            .core
            .tools
            .totals(&ToolExecutionFilter::default())
            .await?;
        Ok(ActivityStats {
            events_today: row.events_today,
            events_this_week: row.events_this_week,
            total_edits: row.total_edits,
            mcp_tool_calls: tools.executions,
            mcp_errors: tools.failed,
            total_logins: row.total_logins,
        })
    }

    pub async fn list_usage_timeseries(
        &self,
        interval: &str,
        bucket_interval: &str,
    ) -> Result<Vec<TimeSeriesBucket>, RepoError> {
        let (trunc, bucket) = if bucket_interval.contains("hour") {
            ("hour", TimeBucket::Hour)
        } else {
            ("day", TimeBucket::Day)
        };
        let mut buckets = sqlx::query_as!(
            TimeSeriesBucket,
            r#"WITH buckets AS (
            SELECT generate_series(
                date_trunc($1, NOW() - $2::text::interval),
                NOW(),
                $3::text::interval
            ) AS bucket
        ),
        activity AS (
            SELECT
                date_trunc($1, a.created_at) AS bucket,
                COUNT(*) FILTER (WHERE a.category = 'marketplace_edit')::BIGINT AS edits,
                COUNT(DISTINCT a.user_id)::BIGINT AS active_users,
                COUNT(*) FILTER (WHERE a.category = 'login')::BIGINT AS logins
            FROM user_activity a
            WHERE a.created_at >= NOW() - $2::text::interval
            GROUP BY 1
        )
        SELECT
            b.bucket AS "bucket!",
            0::BIGINT AS "tool_uses!",
            COALESCE(d.edits, 0)::BIGINT AS "prompts!",
            COALESCE(d.active_users, 0)::BIGINT AS "active_users!",
            COALESCE(d.logins, 0)::BIGINT AS "sessions!",
            0::BIGINT AS "errors!"
        FROM buckets b
        LEFT JOIN activity d ON d.bucket = b.bucket
        ORDER BY b.bucket"#,
            trunc,
            interval,
            bucket_interval,
        )
        .fetch_all(&self.pool)
        .await?;
        let Some(since) = buckets.first().map(|b| b.bucket) else {
            return Ok(buckets);
        };
        let filter = ToolExecutionFilter {
            since: Some(since),
            ..ToolExecutionFilter::default()
        };
        for point in self.core.tools.series(&filter, bucket, None).await? {
            if let Some(b) = buckets
                .iter_mut()
                .rev()
                .find(|b| b.bucket <= point.bucket_start)
            {
                b.tool_uses += point.executions;
                b.errors += point.failed;
            }
        }
        Ok(buckets)
    }

    pub async fn get_active_users_24h(&self) -> Result<i64, RepoError> {
        let since = Utc::now() - Duration::hours(24);
        let mut active: HashSet<UserId> = sqlx::query_scalar!(
            r#"SELECT DISTINCT user_id AS "user_id!" FROM user_activity WHERE created_at >= $1"#,
            since
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(UserId::new)
        .collect();
        active.extend(
            self.tool_users_since(Some(since))
                .await?
                .into_iter()
                .map(|(id, _, _)| id),
        );
        let people = self.core.people().await?;
        Ok(
            i64::try_from(active.iter().filter(|id| people.contains_key(*id)).count())
                .unwrap_or(i64::MAX),
        )
    }

    pub(super) async fn tool_users_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<(UserId, i64, Option<DateTime<Utc>>)>, RepoError> {
        let filter = ToolExecutionFilter {
            since,
            ..ToolExecutionFilter::default()
        };
        Ok(self
            .core
            .tools
            .aggregate(&filter, Some(ToolExecutionDimension::User), None, 100_000)
            .await?
            .into_iter()
            .map(|g| (UserId::new(g.key), g.executions, g.last_at))
            .collect())
    }
}
