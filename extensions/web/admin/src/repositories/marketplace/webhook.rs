//! Records plugin usage events emitted over the webhook path.

use systemprompt::identifiers::{PluginId, SessionId, UserId};

use crate::error::AdminError;
use crate::repositories::MarketplaceRepository;

#[derive(Debug, Clone, Copy)]
pub struct UsageEventParams<'a> {
    pub plugin_id: &'a PluginId,
    pub user_id: &'a UserId,
    pub session_id: &'a SessionId,
    pub event_type: &'a str,
    pub tool_name: Option<&'a str>,
    // JSON: arbitrary per-event metadata posted by the plugin hook.
    pub metadata: &'a serde_json::Value,
    pub description: Option<&'a str>,
    pub prompt_preview: Option<&'a str>,
    pub cwd: Option<&'a str>,
    pub dedup_key: &'a str,
    pub content_input_bytes: i64,
    pub content_output_bytes: i64,
    pub loc_added: i64,
    pub loc_removed: i64,
}

impl MarketplaceRepository {
    pub async fn insert_plugin_usage_event(
        &self,
        params: &UsageEventParams<'_>,
    ) -> Result<bool, AdminError> {
        let id = uuid::Uuid::new_v4().to_string();

        let result = sqlx::query!(
            "INSERT INTO plugin_usage_events
            (id, user_id, session_id, event_type, tool_name, metadata, plugin_id,
             description, prompt_preview, cwd, dedup_key,
             content_input_bytes, content_output_bytes, loc_added, loc_removed)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
         ON CONFLICT (dedup_key) WHERE dedup_key IS NOT NULL DO NOTHING",
            &id,
            params.user_id.as_str(),
            params.session_id.as_str(),
            params.event_type,
            params.tool_name,
            params.metadata,
            params.plugin_id.as_str(),
            params.description,
            params.prompt_preview,
            params.cwd,
            params.dedup_key,
            params.content_input_bytes,
            params.content_output_bytes,
            params.loc_added,
            params.loc_removed,
        )
        .execute(&self.pool)
        .await
        .map_err(|error| {
            if let Some(db) = error.as_database_error() {
                match db.code().as_deref() {
                    Some("23505") => {
                        return AdminError::Conflict(
                            "Event ID was already used with different content".to_owned(),
                        );
                    },
                    Some("23514" | "23503") => {
                        return AdminError::Forbidden("Invalid session ownership".to_owned());
                    },
                    _ => {},
                }
            }
            tracing::error!(%error, "Event persistence unavailable");
            AdminError::Unavailable(
                "Event was not accepted; retry with the same event ID".to_owned(),
            )
        })?;

        Ok(result.rows_affected() > 0)
    }
}
