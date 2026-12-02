//! The stored messages of the requests a transcript is built from.

use chrono::{DateTime, Utc};
use systemprompt::identifiers::{AiRequestId, AiToolCallId};

use crate::repositories::{AnalyticsRepository, RepoError};

#[derive(Debug, Clone)]
pub struct ContextMessageRow {
    pub request_id: AiRequestId,
    pub role: String,
    pub sequence_number: i32,
    pub content: String,
    // Why: the tool_use id a result message answers, when the gateway kept it.
    pub tool_call_id: Option<AiToolCallId>,
    pub name: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl AnalyticsRepository {
    pub async fn list_messages_for_requests(
        &self,
        request_ids: &[String],
    ) -> Result<Vec<ContextMessageRow>, RepoError> {
        if request_ids.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<AiRequestId> = request_ids.iter().map(AiRequestId::new).collect();
        Ok(self
            .core
            .ai_requests
            .list_messages_for_requests(&ids)
            .await?
            .into_iter()
            .map(|m| ContextMessageRow {
                request_id: m.request_id,
                role: m.role.as_str().to_owned(),
                sequence_number: m.sequence_number,
                content: m.content,
                tool_call_id: m.tool_call_id,
                name: m.name,
                created_at: m.created_at,
            })
            .collect())
    }
}
