//! The document rows of a conversation bundle and how each repository row
//! becomes one. Identifiers leave as plain strings and payloads leave as the
//! JSON they were stored as, so the file needs no knowledge of the console's
//! newtypes to be read.

use chrono::{DateTime, Utc};
use serde::Serialize;
use systemprompt::identifiers::ArtifactId;

use crate::repositories::analysis::conversations::planes::ConversationTurnRow;
use crate::repositories::analytics::context_detail::{ContextMessageRow, ContextRequestRow};
use crate::repositories::analytics::context_tool_calls::ContextToolCallRow;

#[derive(Debug, Serialize)]
pub(crate) struct RequestDoc {
    pub request_id: String,
    pub created_at: DateTime<Utc>,
    pub kind: String,
    pub trace_id: Option<String>,
    pub gateway_conversation_id: Option<String>,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub requested_model: Option<String>,
    pub route_match: Option<String>,
    pub status: String,
    pub finish_reason: Option<String>,
    pub error_message: Option<String>,
    pub is_streaming: Option<bool>,
    pub message_count: i64,
    pub max_tokens: Option<i32>,
    pub input_tokens: Option<i32>,
    pub output_tokens: Option<i32>,
    pub cache_read_tokens: Option<i32>,
    pub cache_creation_tokens: Option<i32>,
    pub reasoning_tokens: Option<i64>,
    pub cost_microdollars: i64,
    pub latency_ms: Option<i32>,
    pub upstream_latency_ms: Option<i32>,
    pub tool_calls: Option<i64>,
    pub tool_names: Vec<String>,
    pub safety_findings: Option<i64>,
    pub safety_blocked: Option<i64>,
}

pub(crate) fn request_doc(r: &ContextRequestRow, turn: Option<&ConversationTurnRow>) -> RequestDoc {
    RequestDoc {
        request_id: r.id.as_str().to_owned(),
        created_at: r.created_at,
        kind: r.effective_kind.clone(),
        trace_id: r.trace_id.as_ref().map(|t| t.as_str().to_owned()),
        gateway_conversation_id: r
            .gateway_conversation_id
            .as_ref()
            .map(|g| g.as_str().to_owned()),
        provider: turn.and_then(|t| t.provider.clone()),
        model: r.model.clone(),
        requested_model: turn.and_then(|t| t.requested_model.clone()),
        route_match: turn.and_then(|t| t.route_match.clone()),
        status: r.status.clone(),
        finish_reason: turn.and_then(|t| t.finish_reason.clone()),
        error_message: turn.and_then(|t| t.error_message.clone()),
        is_streaming: turn.map(|t| t.is_streaming),
        message_count: r.message_count,
        max_tokens: r.max_tokens,
        input_tokens: r.input_tokens,
        output_tokens: r.output_tokens,
        cache_read_tokens: r.cache_read_tokens,
        cache_creation_tokens: r.cache_creation_tokens,
        reasoning_tokens: turn.map(|t| t.reasoning_tokens),
        cost_microdollars: r.cost_microdollars,
        latency_ms: r.latency_ms,
        upstream_latency_ms: turn.and_then(|t| t.upstream_latency_ms),
        tool_calls: turn.map(|t| t.tool_calls),
        tool_names: turn.map(|t| t.tool_names.clone()).unwrap_or_default(),
        safety_findings: turn.map(|t| t.safety_findings),
        safety_blocked: turn.map(|t| t.safety_blocked),
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct MessageDoc {
    pub request_id: String,
    pub sequence_number: i32,
    pub role: String,
    pub content: String,
    pub tool_call_id: Option<String>,
    pub created_at: DateTime<Utc>,
}

pub(crate) fn message_doc(m: &ContextMessageRow, body: impl Fn(&str) -> String) -> MessageDoc {
    MessageDoc {
        request_id: m.request_id.as_str().to_owned(),
        sequence_number: m.sequence_number,
        role: m.role.clone(),
        content: body(&m.content),
        tool_call_id: m.tool_call_id.as_ref().map(|id| id.as_str().to_owned()),
        created_at: m.created_at,
    }
}

// JSON: tool arguments and results are shaped by each tool's own schema and
// leave the console exactly as the gateway stored them.
#[derive(Debug, Serialize)]
pub(crate) struct ToolCallDoc {
    pub request_id: String,
    pub sequence_number: i32,
    pub tool_name: String,
    pub tool_use_id: Option<String>,
    pub tool_input: serde_json::Value,
    pub tool_result: Option<serde_json::Value>,
    pub artifact_id: Option<ArtifactId>,
    pub artifact_structured: bool,
    pub created_at: DateTime<Utc>,
}

pub(crate) fn tool_call_doc(t: &ContextToolCallRow) -> ToolCallDoc {
    ToolCallDoc {
        request_id: t.request_id.as_str().to_owned(),
        sequence_number: t.sequence_number,
        tool_name: t.tool_name.clone(),
        tool_use_id: t.ai_tool_call_id.as_ref().map(|id| id.as_str().to_owned()),
        tool_input: t.tool_input.clone(),
        tool_result: t.tool_result_payload.clone(),
        artifact_id: t.artifact_id.clone(),
        artifact_structured: t.artifact_structured,
        created_at: t.created_at,
    }
}
