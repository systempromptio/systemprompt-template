//! Context-detail repository — drives `/admin/contexts/{id}`.
//!
//! A context is the persisted state of an AI conversation: core's context
//! record plus every request core's gateway logged against that `context_id`.
//!
//! Message and tool-call bodies are fetched by request id, never by context.
//! The gateway stores the whole message array on every request, so a context's
//! message rows grow with the square of its turns; a context-wide query needs
//! a cap, and any cap on it silently truncates the one request the transcript
//! is actually built from. The caller names the handful of requests it needs
//! (`transcript_view::transcript_request_ids`) and the queries stay bounded by
//! the transcript rather than by the conversation's whole history.
//!
//! Tool calls live in the sibling `context_tool_calls` module and are
//! re-exported here so a caller that reads a context reads it whole.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use systemprompt::ai::repository::AiRequestFilter;
use systemprompt::identifiers::{
    AiRequestId, ContextId, GatewayConversationId, SessionId, TraceId, UserId,
};

pub use super::context_messages::ContextMessageRow;
pub use super::context_tool_calls::ContextToolCallRow;
use crate::repositories::{AnalyticsRepository, RepoError};

// Why: a conversation of any sane size fits well inside this; the cap only
// exists so a runaway context cannot pull an unbounded result set into memory.
// It is taken newest-first and reversed, so what a cap drops is always the
// oldest history rather than the transcript the reader is built from.
const REQUEST_CAP: i64 = 5000;

fn in_context(context_id: &ContextId) -> AiRequestFilter {
    AiRequestFilter {
        context_id: Some(context_id.clone()),
        ..AiRequestFilter::default()
    }
}

#[derive(Debug, Clone)]
pub struct ContextHeader {
    pub context_id: ContextId,
    pub user_id: Option<UserId>,
    pub display_name: Option<String>,
    pub session_id: Option<SessionId>,
    pub name: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    // Why: the Claude Code session uuid, which is also the key into the hook
    // pipeline's `plugin_session_summaries` row the next two fields come from.
    pub client_session_id: Option<String>,
    pub ai_title: Option<String>,
    pub hook_status: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ContextKpis {
    pub request_count: i64,
    pub trace_count: i64,
    pub error_count: i64,
    // Why: `input_tokens` is the uncached count — core stores the four
    // billable counts disjointly — so the wire volume a session sent is the
    // three summed, and a session whose cache never hit shows it here.
    pub total_input_tokens: i64,
    pub total_cache_read_tokens: i64,
    pub total_cache_creation_tokens: i64,
    pub total_output_tokens: i64,
    pub total_cost_microdollars: i64,
    pub first_request_at: Option<DateTime<Utc>>,
    pub last_request_at: Option<DateTime<Utc>>,
    pub model: Option<String>,
    pub turn_count: i64,
    pub side_call_count: i64,
    pub side_call_cost_microdollars: i64,
    pub tool_call_count: i64,
    pub models: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ContextRequestRow {
    pub id: AiRequestId,
    pub trace_id: Option<TraceId>,
    // Why: NULL for a gateway-rejected request, which never reached a provider.
    pub model: Option<String>,
    pub status: String,
    pub latency_ms: Option<i32>,
    pub input_tokens: Option<i32>,
    pub cache_read_tokens: Option<i32>,
    pub cache_creation_tokens: Option<i32>,
    pub output_tokens: Option<i32>,
    pub cost_microdollars: i64,
    pub created_at: DateTime<Utc>,
    // Why: 'turn' | 'probe' | 'utility', as `conversation_requests` decides it.
    pub effective_kind: String,
    pub gateway_conversation_id: Option<GatewayConversationId>,
    pub max_tokens: Option<i32>,
    pub message_count: i64,
}

impl AnalyticsRepository {
    pub async fn find_context_header(
        &self,
        context_id: &ContextId,
    ) -> Result<Option<ContextHeader>, RepoError> {
        let record = self
            .core
            .contexts
            .list_records(std::slice::from_ref(context_id))
            .await?
            .pop();
        let latest = self
            .core
            .requests
            .list(&in_context(context_id), 1, 0)
            .await?
            .pop();
        if record.is_none() && latest.is_none() {
            return Ok(None);
        }
        let client_session_id = latest
            .as_ref()
            .and_then(|r| r.client_session_id.as_ref().map(ToString::to_string));
        let hook = match &client_session_id {
            Some(client) => sqlx::query!(
                "SELECT ai_title, status FROM plugin_session_summaries WHERE session_id = $1",
                client
            )
            .fetch_optional(&self.pool)
            .await?
            .map(|s| (s.ai_title, s.status)),
            None => None,
        };
        let user_id = record
            .as_ref()
            .map(|c| c.user_id.clone())
            .or_else(|| latest.as_ref().map(|r| r.user_id.clone()));
        let display_name = match &user_id {
            Some(id) => self
                .core
                .users_by_id(std::slice::from_ref(id))
                .await?
                .remove(id)
                .and_then(|u| u.display_name),
            None => None,
        };
        let (ai_title, hook_status) = hook.unwrap_or_default();
        Ok(Some(ContextHeader {
            context_id: context_id.clone(),
            user_id,
            display_name,
            session_id: record
                .as_ref()
                .and_then(|c| c.session_id.clone())
                .or_else(|| latest.and_then(|r| r.session_id)),
            name: record.as_ref().map(|c| c.name.clone()),
            created_at: record.as_ref().map(|c| c.created_at),
            updated_at: record.map(|c| c.updated_at),
            client_session_id,
            ai_title,
            hook_status,
        }))
    }

    pub async fn get_context_kpis(&self, context_id: &ContextId) -> Result<ContextKpis, RepoError> {
        let row = sqlx::query!(
            r#"
        SELECT
            COUNT(*)::bigint                                   AS "request_count!",
            COUNT(DISTINCT cr.trace_id)::bigint                AS "trace_count!",
            COUNT(*) FILTER (WHERE cr.status = 'failed')::bigint AS "error_count!",
            COALESCE(SUM(cr.input_tokens), 0)::bigint          AS "total_input_tokens!",
            COALESCE(SUM(cr.output_tokens), 0)::bigint         AS "total_output_tokens!",
            COALESCE(SUM(cr.cost_microdollars), 0)::bigint     AS "total_cost_microdollars!",
            MIN(cr.created_at)                                 AS "first_request_at?",
            MAX(cr.created_at)                                 AS "last_request_at?",
            (ARRAY_AGG(cr.model ORDER BY cr.created_at DESC)
                FILTER (WHERE cr.effective_kind = 'turn' AND cr.model IS NOT NULL))[1]
                                                               AS "model?",
            COUNT(*) FILTER (WHERE cr.effective_kind = 'turn')::bigint  AS "turn_count!",
            COUNT(*) FILTER (WHERE cr.effective_kind <> 'turn')::bigint AS "side_call_count!",
            COALESCE(SUM(cr.cost_microdollars) FILTER (WHERE cr.effective_kind <> 'turn'), 0)::bigint
                                                               AS "side_call_cost_microdollars!",
            COALESCE(ARRAY_AGG(cr.id) FILTER (WHERE cr.effective_kind = 'turn'),
                     ARRAY[]::text[])                          AS "turn_ids!: Vec<String>",
            COALESCE(ARRAY_AGG(DISTINCT cr.model) FILTER (WHERE cr.model IS NOT NULL),
                     ARRAY[]::text[])                          AS "models!: Vec<String>"
        FROM conversation_requests cr
        WHERE cr.context_id = $1
        "#,
            context_id.as_str()
        )
        .fetch_one(&self.pool)
        .await?;
        let cached = self.core.requests.totals(&in_context(context_id)).await?;
        let turn_ids: Vec<AiRequestId> = row.turn_ids.iter().map(AiRequestId::new).collect();
        let tool_calls = self
            .core
            .ai_requests
            .list_tool_calls_for_requests(&turn_ids)
            .await?;
        Ok(ContextKpis {
            request_count: row.request_count,
            trace_count: row.trace_count,
            error_count: row.error_count,
            total_input_tokens: row.total_input_tokens,
            total_cache_read_tokens: cached.cache_read_tokens,
            total_cache_creation_tokens: cached.cache_creation_tokens,
            total_output_tokens: row.total_output_tokens,
            total_cost_microdollars: row.total_cost_microdollars,
            first_request_at: row.first_request_at,
            last_request_at: row.last_request_at,
            model: row.model,
            turn_count: row.turn_count,
            side_call_count: row.side_call_count,
            side_call_cost_microdollars: row.side_call_cost_microdollars,
            tool_call_count: i64::try_from(tool_calls.len()).unwrap_or(i64::MAX),
            models: row.models,
        })
    }

    pub async fn list_context_requests(
        &self,
        context_id: &ContextId,
    ) -> Result<Vec<ContextRequestRow>, RepoError> {
        let classified = sqlx::query!(
            r#"SELECT cr.id AS "id!", cr.effective_kind AS "effective_kind!",
                  cr.gateway_conversation_id AS "gateway_conversation_id?: GatewayConversationId"
             FROM conversation_requests cr
            WHERE cr.context_id = $1"#,
            context_id.as_str()
        )
        .fetch_all(&self.pool)
        .await?;
        let kinds: HashMap<String, (String, Option<GatewayConversationId>)> = classified
            .into_iter()
            .map(|r| (r.id, (r.effective_kind, r.gateway_conversation_id)))
            .collect();
        let requests = self
            .core
            .requests
            .list(&in_context(context_id), REQUEST_CAP, 0)
            .await?;
        let ids: Vec<AiRequestId> = requests.iter().map(|r| r.id.clone()).collect();
        let messages: HashMap<AiRequestId, i64> = self
            .core
            .ai_requests
            .count_children_for_requests(&ids)
            .await?
            .into_iter()
            .map(|c| (c.request_id, c.messages))
            .collect();
        // Why: the cap has to fall on the OLDEST requests, never the newest. The
        // transcript is built from the latest request of each thread, so a
        // cap taken ascending drops exactly the rows the reader needs and the page
        // renders empty while the KPI tiles still report the real totals.
        Ok(requests
            .into_iter()
            .rev()
            .map(|r| {
                let (effective_kind, gateway_conversation_id) =
                    kinds.get(r.id.as_str()).cloned().unwrap_or_default();
                ContextRequestRow {
                    message_count: messages.get(&r.id).copied().unwrap_or(0),
                    id: r.id,
                    trace_id: r.trace_id,
                    model: r.model,
                    status: r.status.as_str().to_owned(),
                    latency_ms: r.latency_ms,
                    input_tokens: r.input_tokens,
                    cache_read_tokens: r.cache_read_tokens,
                    cache_creation_tokens: r.cache_creation_tokens,
                    output_tokens: r.output_tokens,
                    cost_microdollars: r.cost_microdollars,
                    created_at: r.created_at,
                    effective_kind,
                    gateway_conversation_id,
                    max_tokens: r.max_tokens,
                }
            })
            .collect())
    }
}
