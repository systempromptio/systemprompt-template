//! Everything the single-user detail page renders.

use systemprompt::identifiers::{Email, SessionId, UserId};
use systemprompt::users::UserStatus;

use crate::repositories::{RepoError, UsersRepository, display_name};
use crate::types::{EventTypeCount, ToolUsageCount, UserSession, UserSummary};

impl UsersRepository {
    pub async fn find_user_detail(
        &self,
        user_id: &UserId,
    ) -> Result<Option<crate::types::UserDetail>, RepoError> {
        let Some(user) = self.core.users.find_by_id(user_id).await? else {
            return Ok(None);
        };
        let activity = sqlx::query!(
            r#"SELECT
                (SELECT MAX(created_at) FROM user_activity WHERE user_id = $1) AS last_ua,
                (SELECT COUNT(*) FROM user_activity WHERE user_id = $1)::BIGINT AS "total_events!",
                (SELECT COUNT(*) FROM user_activity WHERE user_id = $1 AND category = 'login')::BIGINT
                    AS "logins!",
                (SELECT entity_name FROM user_activity
                  WHERE user_id = $1 AND entity_name IS NOT NULL
                  ORDER BY created_at DESC LIMIT 1) AS last_tool,
                (SELECT COUNT(*) FILTER (WHERE event_type LIKE '%UserPromptSubmit%')
                   FROM plugin_usage_events WHERE user_id = $1)::BIGINT AS "prompts!",
                (SELECT COUNT(DISTINCT session_id) FROM plugin_usage_events WHERE user_id = $1)::BIGINT
                    AS "sessions!",
                (SELECT MAX(created_at) FROM plugin_usage_events WHERE user_id = $1) AS last_pe,
                (SELECT COALESCE(SUM(content_input_bytes), 0) + COALESCE(SUM(content_output_bytes), 0)
                   FROM plugin_usage_daily WHERE user_id = $1)::BIGINT AS "bytes!""#,
            user_id.as_str(),
        )
        .fetch_one(&self.pool)
        .await?;
        let summary = UserSummary {
            display_name: Some(display_name(&user)),
            email: Email::try_new(user.email.clone()).ok(),
            is_active: user.status == UserStatus::Active,
            last_active: activity.last_ua.max(activity.last_pe),
            user_id: user.id.clone(),
            roles: user.roles.clone(),
            total_events: activity.total_events,
            last_tool: activity.last_tool,
            custom_skills_count: 0,
            preferred_client: None,
            prompts: activity.prompts,
            sessions: activity.sessions,
            bytes: activity.bytes,
            logins: activity.logins,
        };
        #[cfg(any(feature = "gateway", feature = "mcp"))]
        let summary = {
            let mut rows = [summary];
            self.merge_member_activity(&mut rows).await?;
            let [summary] = rows;
            summary
        };

        Ok(Some(
            self.build_user_detail(user_id, summary, user.created_at)
                .await,
        ))
    }

    async fn build_user_detail(
        &self,
        user_id: &UserId,
        summary: UserSummary,
        created_at: chrono::DateTime<chrono::Utc>,
    ) -> crate::types::UserDetail {
        let recent_activity = self
            .list_user_recent_activity(user_id)
            .await
            .unwrap_or_else(|e| {
                tracing::warn!(user_id = %user_id, error = %e, "Failed to load user activity");
                Vec::new()
            });
        let activity_summary = self
            .list_user_activity_summary(user_id)
            .await
            .unwrap_or_else(|e| {
                tracing::warn!(user_id = %user_id, error = %e, "Failed to load activity summary");
                Vec::new()
            });
        let sessions = self.list_user_sessions(user_id).await.unwrap_or_else(|e| {
            tracing::warn!(user_id = %user_id, error = %e, "Failed to load user sessions");
            Vec::new()
        });
        let event_type_breakdown = self.list_user_event_type_breakdown(user_id)
        .await
        .unwrap_or_else(|e| {
            tracing::warn!(user_id = %user_id, error = %e, "Failed to load event type breakdown");
            Vec::new()
        });
        let top_tools = self.list_user_top_tools(user_id).await.unwrap_or_else(|e| {
            tracing::warn!(user_id = %user_id, error = %e, "Failed to load top tools");
            Vec::new()
        });

        crate::types::UserDetail {
            user_id: summary.user_id,
            display_name: summary.display_name,
            email: summary.email,
            roles: summary.roles,
            is_active: summary.is_active,
            last_active: summary.last_active,
            total_events: summary.total_events,
            custom_skills_count: summary.custom_skills_count,
            preferred_client: summary.preferred_client,
            created_at,
            recent_activity,
            activity_summary,
            sessions,
            event_type_breakdown,
            top_tools,
        }
    }

    pub async fn list_user_sessions(
        &self,
        user_id: &UserId,
    ) -> Result<Vec<UserSession>, sqlx::Error> {
        let rows = sqlx::query!(
            r#"SELECT
            session_id as "session_id!",
            started_at,
            total_events::BIGINT as "total_events!",
            tool_uses::BIGINT as "tool_uses!",
            prompts::BIGINT as "prompts!",
            errors::BIGINT as "errors!",
            COALESCE(content_input_bytes, 0)::BIGINT as "content_input_bytes!",
            COALESCE(content_output_bytes, 0)::BIGINT as "content_output_bytes!",
            COALESCE(subagent_spawns, 0)::BIGINT as "subagent_spawns!"
        FROM plugin_session_summaries
        WHERE user_id = $1
        ORDER BY COALESCE(started_at, created_at) DESC
        LIMIT 20"#,
            user_id.as_str(),
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|r| UserSession {
                session_id: SessionId::new(r.session_id),
                started_at: r.started_at,
                total_events: r.total_events,
                tool_uses: r.tool_uses,
                prompts: r.prompts,
                errors: r.errors,
                content_input_bytes: r.content_input_bytes,
                content_output_bytes: r.content_output_bytes,
                subagent_spawns: r.subagent_spawns,
            })
            .collect())
    }

    pub async fn list_user_event_type_breakdown(
        &self,
        user_id: &UserId,
    ) -> Result<Vec<EventTypeCount>, sqlx::Error> {
        sqlx::query_as!(
            EventTypeCount,
            r#"SELECT
            event_type as "event_type!",
            SUM(event_count)::BIGINT as "count!"
        FROM plugin_usage_daily
        WHERE user_id = $1
        GROUP BY event_type
        ORDER BY 2 DESC"#,
            user_id.as_str(),
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn list_user_top_tools(
        &self,
        user_id: &UserId,
    ) -> Result<Vec<ToolUsageCount>, sqlx::Error> {
        sqlx::query_as!(
            ToolUsageCount,
            r#"SELECT
            tool_name as "tool_name!",
            SUM(event_count)::BIGINT as "count!"
        FROM plugin_usage_daily
        WHERE user_id = $1 AND tool_name IS NOT NULL AND tool_name != ''
        GROUP BY tool_name
        ORDER BY 2 DESC
        LIMIT 10"#,
            user_id.as_str(),
        )
        .fetch_all(&self.pool)
        .await
    }
}
