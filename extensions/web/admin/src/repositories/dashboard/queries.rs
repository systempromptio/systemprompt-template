//! Assorted dashboard panels: timelines, leaderboards, and error listings.

use std::collections::HashMap;

use chrono::{DateTime, Duration, Utc};
use systemprompt::identifiers::{Email, UserId};
use systemprompt::mcp::repository::{ToolExecutionDimension, ToolExecutionFilter};
use systemprompt::models::mcp::McpToolExecutionStatus;

use crate::repositories::{DashboardRepository, RepoError, display_name};
use crate::types::{HourlyActivity, RecentMcpError, SkillCount, ToolSuccessRate, TopUser};

impl DashboardRepository {
    pub async fn list_top_users(&self) -> Result<Vec<TopUser>, RepoError> {
        let activity = sqlx::query!(
            r#"SELECT a.user_id AS "user_id!",
                  COUNT(*) FILTER (WHERE a.category = 'login')::BIGINT AS "logins!",
                  COUNT(*) FILTER (WHERE a.category = 'marketplace_edit')::BIGINT AS "edits!",
                  MAX(a.created_at) AS "last_active!",
                  (SELECT MAX(p.created_at) FROM plugin_usage_events p
                    WHERE p.user_id = a.user_id) AS last_event
             FROM user_activity a
            GROUP BY a.user_id"#
        )
        .fetch_all(&self.pool)
        .await?;
        let tools: HashMap<UserId, (i64, Option<DateTime<Utc>>)> = self
            .tool_users_since(None)
            .await?
            .into_iter()
            .map(|(id, calls, last)| (id, (calls, last)))
            .collect();
        let people = self.core.people().await?;
        let mut rows: Vec<TopUser> = activity
            .into_iter()
            .filter_map(|a| {
                let user_id = UserId::new(a.user_id);
                let user = people.get(&user_id)?;
                let (mcp_calls, last_mcp) = tools.get(&user_id).copied().unwrap_or((0, None));
                let last_active = [Some(a.last_active), last_mcp, a.last_event]
                    .into_iter()
                    .flatten()
                    .max()
                    .unwrap_or(a.last_active);
                Some(TopUser {
                    display_name: display_name(user),
                    email: Email::try_new(user.email.clone()).ok(),
                    user_id,
                    logins: a.logins,
                    edits: a.edits,
                    mcp_calls,
                    last_active,
                })
            })
            .collect();
        rows.sort_by(|a, b| {
            (b.edits + b.mcp_calls)
                .cmp(&(a.edits + a.mcp_calls))
                .then(b.logins.cmp(&a.logins))
        });
        rows.truncate(10);
        Ok(rows)
    }

    pub async fn list_popular_skills(&self) -> Result<Vec<SkillCount>, RepoError> {
        Ok(self
            .core
            .tools
            .aggregate(
                &ToolExecutionFilter::default(),
                Some(ToolExecutionDimension::Tool),
                None,
                10,
            )
            .await?
            .into_iter()
            .map(|g| SkillCount {
                tool_name: g.key,
                count: g.executions,
            })
            .collect())
    }

    pub async fn list_hourly_activity(&self) -> Result<Vec<HourlyActivity>, RepoError> {
        let since = Utc::now() - Duration::hours(24);
        let mut hours: HashMap<i32, i64> = sqlx::query!(
            r#"SELECT EXTRACT(HOUR FROM created_at)::INT AS "hour!", COUNT(*)::BIGINT AS "count!"
             FROM user_activity WHERE created_at >= $1 GROUP BY 1"#,
            since
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| (r.hour, r.count))
        .collect();
        let filter = ToolExecutionFilter {
            since: Some(since),
            ..ToolExecutionFilter::default()
        };
        for g in self
            .core
            .tools
            .aggregate(&filter, Some(ToolExecutionDimension::HourOfDay), None, 24)
            .await?
        {
            if let Ok(hour) = g.key.parse::<i32>() {
                *hours.entry(hour).or_insert(0) += g.executions;
            }
        }
        let mut out: Vec<HourlyActivity> = hours
            .into_iter()
            .map(|(hour, count)| HourlyActivity { hour, count })
            .collect();
        out.sort_by_key(|h| h.hour);
        Ok(out)
    }

    pub async fn list_recent_mcp_errors(&self) -> Result<Vec<RecentMcpError>, RepoError> {
        let filter = ToolExecutionFilter {
            since: Some(Utc::now() - Duration::hours(24)),
            statuses: Some(vec![McpToolExecutionStatus::Failed]),
            ..ToolExecutionFilter::default()
        };
        Ok(self
            .core
            .tools
            .list(&filter, 5, 0)
            .await?
            .into_iter()
            .map(|r| RecentMcpError {
                tool_name: r.tool_name.as_str().to_owned(),
                created_at: r.started_at,
            })
            .collect())
    }

    pub async fn list_tool_success_rates(&self) -> Result<Vec<ToolSuccessRate>, RepoError> {
        let mut rows: Vec<ToolSuccessRate> = self
            .core
            .tools
            .aggregate(
                &ToolExecutionFilter::default(),
                Some(ToolExecutionDimension::Tool),
                None,
                100_000,
            )
            .await?
            .into_iter()
            .filter(|g| g.executions >= 3)
            .map(|g| ToolSuccessRate {
                success_pct: 100.0 * g.succeeded as f64 / g.executions as f64,
                tool_name: g.key,
                total: g.executions,
                successes: g.succeeded,
                failures: g.failed,
            })
            .collect();
        rows.sort_by(|a, b| {
            a.success_pct
                .total_cmp(&b.success_pct)
                .then(b.total.cmp(&a.total))
        });
        rows.truncate(15);
        Ok(rows)
    }
}
