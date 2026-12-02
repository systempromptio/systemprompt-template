//! Session-scoped reads over recorded hook events.

use crate::repositories::DashboardRepository;
use systemprompt::identifiers::{SessionId, UserId};

impl DashboardRepository {
    pub async fn mark_session_ended(&self, session_id: &SessionId) -> Result<(), sqlx::Error> {
        sqlx::query!(
        "UPDATE plugin_session_summaries SET ended_at = NOW(), status = 'completed' WHERE session_id = $1 AND ended_at IS NULL",
        session_id.as_str(),
    )
    .execute(&self.pool)
    .await?;
        Ok(())
    }

    pub async fn count_concurrent_sessions(
        &self,
        user_id: &UserId,
        session_id: &SessionId,
    ) -> Result<i64, sqlx::Error> {
        sqlx::query_scalar!(
        "SELECT COUNT(*)::BIGINT FROM plugin_session_summaries WHERE user_id = $1 AND started_at <= NOW() AND (ended_at IS NULL OR ended_at >= NOW()) AND session_id != $2",
        user_id.as_str(),
        session_id.as_str(),
    )
    .fetch_one(&self.pool)
    .await
    .map(|v| v.unwrap_or(0))
    }

    pub async fn list_session_events(
        &self,
        session_id: &SessionId,
        user_id: &UserId,
    ) -> Result<Vec<SessionEventRow>, sqlx::Error> {
        sqlx::query_as!(
            SessionEventRow,
            r"SELECT event_type, tool_name, cwd
          FROM plugin_usage_events
          WHERE session_id = $1 AND user_id = $2
          ORDER BY created_at ASC",
            session_id.as_str(),
            user_id.as_str(),
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn list_user_messages(
        &self,
        session_id: &SessionId,
        user_id: &UserId,
    ) -> Vec<String> {
        sqlx::query_scalar!(
            r#"SELECT prompt_preview as "prompt_preview!"
          FROM plugin_usage_events
          WHERE session_id = $1 AND user_id = $2 AND event_type = 'UserPromptSubmit'
            AND prompt_preview IS NOT NULL AND prompt_preview != ''
          ORDER BY created_at ASC
          LIMIT 20"#,
            session_id.as_str(),
            user_id.as_str(),
        )
        .fetch_all(&self.pool)
        .await
        .unwrap_or_else(|e| {
            tracing::warn!(error = %e, "Failed to fetch user messages for session");
            Vec::new()
        })
    }

    pub async fn find_session_metrics(&self, session_id: &SessionId) -> Option<SessionMetricsRow> {
        sqlx::query_as!(
        SessionMetricsRow,
        r#"SELECT prompts, unique_files_touched,
                  COALESCE(errors, 0)::BIGINT AS "errors!",
                  COALESCE(subagent_spawns, 0)::BIGINT AS "subagent_spawns!",
                  COALESCE(client_source, '') AS "client_source!",
                  COALESCE(permission_mode, '') AS "permission_mode!",
                  COALESCE(model, '') AS "model!",
                  user_prompts,
                  automated_actions
          FROM plugin_session_summaries
          WHERE session_id = $1"#,
        session_id.as_str(),
    )
    .fetch_optional(&self.pool)
    .await
    .inspect_err(|e| tracing::warn!(error = %e, session_id = %session_id.as_str(), "Failed to fetch session metrics"))
    .ok()
    .flatten()
    }

    pub async fn find_session_timing(
        &self,
        session_id: &SessionId,
        user_id: &UserId,
    ) -> Option<SessionTimingRow> {
        sqlx::query_as!(
        SessionTimingRow,
        r#"SELECT MIN(created_at) AS started, MAX(created_at) AS ended
          FROM plugin_usage_events
          WHERE session_id = $1 AND user_id = $2"#,
        session_id.as_str(),
        user_id.as_str(),
    )
    .fetch_optional(&self.pool)
    .await
    .inspect_err(|e| tracing::warn!(error = %e, session_id = %session_id.as_str(), "Failed to fetch session timing"))
    .ok()
    .flatten()
    }

    pub async fn get_last_message(&self, session_id: &SessionId, user_id: &UserId) -> String {
        sqlx::query_scalar!(
        r#"SELECT COALESCE(prompt_preview, description, '') as "msg!"
          FROM plugin_usage_events
          WHERE session_id = $1 AND user_id = $2
            AND event_type IN ('Stop', 'SubagentStop', 'SessionEnd')
          ORDER BY created_at DESC
          LIMIT 1"#,
        session_id.as_str(),
        user_id.as_str(),
    )
    .fetch_optional(&self.pool)
    .await
    .inspect_err(|e| tracing::warn!(error = %e, session_id = %session_id.as_str(), "Failed to resolve last message"))
    .ok()
    .flatten()
    .unwrap_or_else(String::new)
    }
}


#[derive(sqlx::FromRow, Debug)]
pub struct SessionEventRow {
    pub event_type: String,
    pub tool_name: Option<String>,
    pub cwd: Option<String>,
}


#[derive(Debug)]
pub struct SessionMetricsRow {
    pub prompts: i64,
    pub unique_files_touched: Option<i32>,
    pub errors: i64,
    pub subagent_spawns: i64,
    pub client_source: String,
    pub permission_mode: String,
    pub model: String,
    pub user_prompts: Option<i32>,
    pub automated_actions: Option<i32>,
}


#[derive(Debug, Clone, Copy)]
pub struct SessionTimingRow {
    pub started: Option<chrono::DateTime<chrono::Utc>>,
    pub ended: Option<chrono::DateTime<chrono::Utc>>,
}
