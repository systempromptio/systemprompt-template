//! The turn ledger of one conversation: core's request rows in order, each
//! with the template's turn classification, its tool calls and its safety
//! findings.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use systemprompt::ai::repository::AiRequestFilter;
use systemprompt::identifiers::{AiRequestId, ContextId};

use crate::repositories::{AnalysisRepository, RepoError};

const PLANE_CAP: i64 = 500;

/// One gateway request of the conversation, in order.
#[derive(Debug, Clone)]
pub struct ConversationTurnRow {
    pub request_id: String,
    pub created_at: DateTime<Utc>,
    pub effective_kind: String,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub requested_model: Option<String>,
    pub route_match: Option<String>,
    pub status: String,
    pub finish_reason: Option<String>,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub cache_read_tokens: i64,
    pub cache_creation_tokens: i64,
    pub reasoning_tokens: i64,
    pub cost_microdollars: i64,
    pub latency_ms: Option<i32>,
    pub upstream_latency_ms: Option<i32>,
    pub is_streaming: bool,
    pub max_tokens: Option<i32>,
    pub tool_calls: i64,
    pub tool_names: Vec<String>,
    pub safety_findings: i64,
    pub safety_blocked: i64,
    pub error_message: Option<String>,
}

impl AnalysisRepository {
    pub async fn list_conversation_turns(
        &self,
        context_id: &ContextId,
    ) -> Result<Vec<ConversationTurnRow>, RepoError> {
        let filter = AiRequestFilter {
            context_id: Some(context_id.clone()),
            ..AiRequestFilter::default()
        };
        let requests = &self.core.requests;
        let count = requests.totals(&filter).await?.requests;
        let mut rows = requests
            .list(&filter, PLANE_CAP, (count - PLANE_CAP).max(0))
            .await?;
        rows.reverse();
        let ids: Vec<AiRequestId> = rows.iter().map(|r| r.id.clone()).collect();
        let kinds = self.effective_kinds(context_id).await?;
        let mut tools: HashMap<AiRequestId, Vec<(i32, String)>> = HashMap::new();
        for call in self
            .core
            .ai_requests
            .list_tool_calls_for_requests(&ids)
            .await?
        {
            tools
                .entry(call.request_id)
                .or_default()
                .push((call.sequence_number, call.tool_name.to_string()));
        }
        let mut safety: HashMap<AiRequestId, (i64, i64)> = HashMap::new();
        for finding in self.core.safety.list_for_requests(&ids).await? {
            let entry = safety.entry(finding.ai_request_id).or_default();
            entry.0 += 1;
            entry.1 += i64::from(finding.blocked);
        }
        Ok(rows
            .into_iter()
            .map(|r| {
                let mut names = tools.remove(&r.id).unwrap_or_default();
                names.sort_by_key(|(sequence, _)| *sequence);
                let (findings, blocked) = safety.get(&r.id).copied().unwrap_or_default();
                ConversationTurnRow {
                    request_id: r.id.to_string(),
                    created_at: r.created_at,
                    effective_kind: kinds.get(r.id.as_str()).cloned().unwrap_or_default(),
                    provider: r.provider,
                    model: r.model,
                    requested_model: r.requested_model,
                    route_match: r.route_match,
                    status: r.status.as_str().to_owned(),
                    finish_reason: r.finish_reason,
                    input_tokens: i64::from(r.input_tokens.unwrap_or(0)),
                    output_tokens: i64::from(r.output_tokens.unwrap_or(0)),
                    cache_read_tokens: i64::from(r.cache_read_tokens.unwrap_or(0)),
                    cache_creation_tokens: i64::from(r.cache_creation_tokens.unwrap_or(0)),
                    reasoning_tokens: i64::from(r.reasoning_tokens.unwrap_or(0)),
                    cost_microdollars: r.cost_microdollars,
                    latency_ms: r.latency_ms,
                    upstream_latency_ms: r.upstream_latency_ms,
                    is_streaming: r.is_streaming,
                    max_tokens: r.max_tokens,
                    tool_calls: i64::try_from(names.len()).unwrap_or(i64::MAX),
                    tool_names: names.into_iter().map(|(_, name)| name).collect(),
                    safety_findings: findings,
                    safety_blocked: blocked,
                    error_message: r.error_message,
                }
            })
            .collect())
    }

    pub(super) async fn effective_kinds(
        &self,
        context_id: &ContextId,
    ) -> Result<HashMap<String, String>, RepoError> {
        Ok(sqlx::query!(
            r#"SELECT cr.id AS "id!", cr.effective_kind AS "effective_kind!"
             FROM conversation_requests cr WHERE cr.context_id = $1"#,
            context_id.as_str()
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| (r.id, r.effective_kind))
        .collect())
    }
}
