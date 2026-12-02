//! Tool calls of a context's transcript requests, joined to the artifact the
//! ingest stored for each through the tool-call ledger.
//!
//! Split from `context_detail` so each file stays readable; the caller names
//! the request ids, exactly as it does for messages.

use crate::repositories::{AnalyticsRepository, RepoError};
use chrono::{DateTime, Utc};
use systemprompt::identifiers::{AiRequestId, AiToolCallId, ArtifactId};

#[derive(Debug, Clone)]
pub struct ContextToolCallRow {
    pub request_id: AiRequestId,
    pub tool_name: String,
    pub sequence_number: i32,
    pub ai_tool_call_id: Option<AiToolCallId>,
    // JSON: arbitrary MCP tool arguments, shaped by each tool's own schema.
    pub tool_input: serde_json::Value,
    // JSON: arbitrary MCP tool result payload, shaped by each tool's own schema.
    pub tool_result_payload: Option<serde_json::Value>,
    // Why: the stored artifact of this call, joined by the client tool_use_id.
    pub artifact_id: Option<ArtifactId>,
    pub artifact_structured: bool,
    pub created_at: DateTime<Utc>,
}

impl AnalyticsRepository {
    pub async fn list_tool_calls_for_requests(
        &self,
        request_ids: &[String],
    ) -> Result<Vec<ContextToolCallRow>, RepoError> {
        if request_ids.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<AiRequestId> = request_ids.iter().map(AiRequestId::new).collect();
        let calls = self
            .core
            .ai_requests
            .list_tool_calls_for_requests(&ids)
            .await?;
        let ledger: std::collections::HashMap<String, (Option<ArtifactId>, bool)> = self
            .core
            .ledger
            .list_for_intents(&calls.iter().map(|c| c.id.clone()).collect::<Vec<_>>())
            .await?
            .into_iter()
            .map(|e| (e.intent_id, (e.artifact_id, e.is_structured)))
            .collect();
        Ok(calls
            .into_iter()
            .map(|c| {
                let (artifact_id, artifact_structured) =
                    ledger.get(&c.id).cloned().unwrap_or((None, false));
                ContextToolCallRow {
                    request_id: c.request_id,
                    tool_name: c.tool_name.to_string(),
                    sequence_number: c.sequence_number,
                    ai_tool_call_id: c.ai_tool_call_id,
                    tool_input: serde_json::from_str(&c.tool_input)
                        .unwrap_or(serde_json::Value::Null),
                    tool_result_payload: c.tool_result_payload,
                    artifact_id,
                    artifact_structured,
                    created_at: c.created_at,
                }
            })
            .collect())
    }
}
