//! Set-based recompute of `admin_usage_daily_rollups`.
//!
//! Four idempotent upserts — hook-plane counters, session counts, observed
//! commits, and gateway requests — each recomputing a trailing window of
//! whole days so re-running never double-counts. Dates are UTC to match the
//! hook path's `Utc::now().date_naive()` bucketing. The prompt/tool/error
//! predicates mirror `increment_session_summary`'s classification, so the
//! rollup and the session summaries cannot disagree about what an event is.
//!
//! A fifth pass stamps each row with the person's primary group and project.
//! That is exclusive attribution: one container each, so a container's history
//! sums back to the instance total instead of double-counting anyone who
//! belongs to two.

use crate::error::AdminError;
use crate::repositories::DashboardRepository;

impl DashboardRepository {
    // Why: Recompute rollup rows for every UTC day in the trailing window
    // (`days_back = 1` covers yesterday and today). Returns rows written.
    pub async fn upsert_daily_rollups_for_window(&self, days_back: i32) -> Result<u64, AdminError> {
        let mut written = 0u64;
        written += self.rollup_hook_counters(days_back).await?;
        written += self.rollup_sessions(days_back).await?;
        written += self.rollup_commits(days_back).await?;
        #[cfg(feature = "gateway")]
        {
            written += self.rollup_gateway_requests(days_back).await?;
        }
        written += self.rollup_attribution(days_back).await?;
        Ok(written)
    }

    async fn rollup_hook_counters(&self, days_back: i32) -> Result<u64, AdminError> {
        Ok(sqlx::query!(
            r#"
        INSERT INTO admin_usage_daily_rollups
            (user_id, date, prompts, tool_uses, errors, loc_added_ai, loc_removed_ai)
        SELECT
            user_id,
            date,
            COALESCE(SUM(event_count) FILTER (WHERE event_type LIKE '%UserPromptSubmit%'), 0),
            COALESCE(SUM(event_count)
                FILTER (WHERE event_type IN ('PostToolUse', 'PostToolUseFailure')), 0),
            COALESCE(SUM(error_count), 0),
            COALESCE(SUM(loc_added), 0),
            COALESCE(SUM(loc_removed), 0)
        FROM plugin_usage_daily
        WHERE date >= (NOW() AT TIME ZONE 'UTC')::DATE - ($1::INT)
        GROUP BY user_id, date
        ON CONFLICT (user_id, date) DO UPDATE SET
            prompts = EXCLUDED.prompts,
            tool_uses = EXCLUDED.tool_uses,
            errors = EXCLUDED.errors,
            loc_added_ai = EXCLUDED.loc_added_ai,
            loc_removed_ai = EXCLUDED.loc_removed_ai,
            updated_at = NOW()
        "#,
            days_back,
        )
        .execute(&self.pool)
        .await?
        .rows_affected())
    }

    async fn rollup_sessions(&self, days_back: i32) -> Result<u64, AdminError> {
        Ok(sqlx::query!(
            r#"
        INSERT INTO admin_usage_daily_rollups (user_id, date, sessions_count)
        SELECT
            user_id,
            (started_at AT TIME ZONE 'UTC')::DATE,
            COUNT(*)::INT
        FROM plugin_session_summaries
        WHERE started_at IS NOT NULL
          AND (started_at AT TIME ZONE 'UTC')::DATE >= (NOW() AT TIME ZONE 'UTC')::DATE - ($1::INT)
        GROUP BY user_id, (started_at AT TIME ZONE 'UTC')::DATE
        ON CONFLICT (user_id, date) DO UPDATE SET
            sessions_count = EXCLUDED.sessions_count,
            updated_at = NOW()
        "#,
            days_back,
        )
        .execute(&self.pool)
        .await?
        .rows_affected())
    }

    async fn rollup_commits(&self, days_back: i32) -> Result<u64, AdminError> {
        Ok(sqlx::query!(
        r#"
        INSERT INTO admin_usage_daily_rollups
            (user_id, date, commits_count, commit_insertions, commit_deletions)
        SELECT
            user_id,
            (committed_at AT TIME ZONE 'UTC')::DATE,
            COUNT(*)::INT,
            COALESCE(SUM(insertions), 0)::BIGINT,
            COALESCE(SUM(deletions), 0)::BIGINT
        FROM user_commits
        WHERE (committed_at AT TIME ZONE 'UTC')::DATE >= (NOW() AT TIME ZONE 'UTC')::DATE - ($1::INT)
        GROUP BY user_id, (committed_at AT TIME ZONE 'UTC')::DATE
        ON CONFLICT (user_id, date) DO UPDATE SET
            commits_count = EXCLUDED.commits_count,
            commit_insertions = EXCLUDED.commit_insertions,
            commit_deletions = EXCLUDED.commit_deletions,
            updated_at = NOW()
        "#,
        days_back,
    )
    .execute(&self.pool)
    .await?
    .rows_affected())
    }

    #[cfg(feature = "gateway")]
    async fn rollup_gateway_requests(&self, days_back: i32) -> Result<u64, AdminError> {
        use systemprompt::ai::repository::{AiRequestDimension, AiRequestFilter};
        use systemprompt::models::analytics::TimeBucket;
        let today = chrono::Utc::now().date_naive();
        let since = (today - chrono::Duration::days(i64::from(days_back)))
            .and_time(chrono::NaiveTime::MIN)
            .and_utc();
        let filter = AiRequestFilter {
            since: Some(since),
            production_only: true,
            ..AiRequestFilter::default()
        };
        let points: Vec<_> = self
            .core
            .requests
            .series(&filter, TimeBucket::Day, Some(AiRequestDimension::User))
            .await?
            .into_iter()
            .filter(|p| !p.key.is_empty() && p.requests > 0)
            .collect();
        let users: Vec<String> = points.iter().map(|p| p.key.clone()).collect();
        let dates: Vec<chrono::NaiveDate> =
            points.iter().map(|p| p.bucket_start.date_naive()).collect();
        let requests: Vec<i64> = points.iter().map(|p| p.requests).collect();
        let input: Vec<i64> = points.iter().map(|p| p.input_tokens).collect();
        let output: Vec<i64> = points.iter().map(|p| p.output_tokens).collect();
        let cost: Vec<i64> = points.iter().map(|p| p.cost_microdollars).collect();
        Ok(sqlx::query!(
            r#"
        INSERT INTO admin_usage_daily_rollups
            (user_id, date, ai_requests_count, input_tokens, output_tokens, cost_microdollars)
        SELECT * FROM UNNEST($1::TEXT[], $2::DATE[], $3::BIGINT[], $4::BIGINT[], $5::BIGINT[], $6::BIGINT[])
        ON CONFLICT (user_id, date) DO UPDATE SET
            ai_requests_count = EXCLUDED.ai_requests_count,
            input_tokens = EXCLUDED.input_tokens,
            output_tokens = EXCLUDED.output_tokens,
            cost_microdollars = EXCLUDED.cost_microdollars,
            updated_at = NOW()
        "#,
            &users,
            &dates,
            &requests,
            &input,
            &output,
            &cost,
        )
        .execute(&self.pool)
        .await?
        .rows_affected())
    }

    async fn rollup_attribution(&self, days_back: i32) -> Result<u64, AdminError> {
        Ok(sqlx::query!(
            r"
        UPDATE admin_usage_daily_rollups r
        SET group_id = d.primary_group_id,
            project_id = d.primary_project_id,
            updated_at = NOW()
        FROM user_scope_defaults d
        WHERE d.user_id = r.user_id
          AND r.date >= (NOW() AT TIME ZONE 'UTC')::DATE - ($1::INT)
          AND (r.group_id IS DISTINCT FROM d.primary_group_id
               OR r.project_id IS DISTINCT FROM d.primary_project_id)
        ",
            days_back,
        )
        .execute(&self.pool)
        .await?
        .rows_affected())
    }
}
