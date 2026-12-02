//! The other planes of one conversation, read beside its fact row.
//!
//! For `/admin/analysis/conversations/{id}`: the turn ledger from core's
//! request log, tool calls from `tool_activity` (intent → execution → result,
//! with the artifact rule applied), core's governance decisions, the skills
//! invoked with the marketplace version served at the time, and core's safety
//! scanner findings.

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use systemprompt::governance::authz::DecisionFilter;
use systemprompt::identifiers::{
    AiRequestId, ArtifactId, ContextId, MarketplaceId, PluginId, SessionId,
};

use crate::repositories::{AnalysisRepository, RepoError};

const PLANE_CAP: i64 = 500;

pub use super::turns::ConversationTurnRow;

impl AnalysisRepository {
    pub async fn list_conversation_tool_calls(
        &self,
        context_id: &ContextId,
        client_session_id: Option<&str>,
    ) -> Result<Vec<ConversationToolCallRow>, sqlx::Error> {
        let rows = sqlx::query!(
            r#"SELECT t.tool_name, t.server_name, t.state AS "state!", t.source, t.execution_status,
                  t.execution_time_ms::bigint AS execution_time_ms, t.occurred_at,
                  t.artifact_id AS "artifact_id?: ArtifactId", t.artifact_type, t.artifact_title,
                  t.artifact_kind, t.input_summary, COALESCE(t.is_builtin, false) AS "is_builtin!",
                  COALESCE(t.is_structured, false) AS "is_structured!", t.payload_bytes,
                  t.is_error, t.error_message, t.request_id
           FROM tool_activity t
           WHERE t.context_id = $1 OR t.execution_context_id = $1
              OR ($2::text IS NOT NULL AND (t.execution_trace_id = $2 OR t.session_id = $2))
           ORDER BY t.occurred_at NULLS LAST
           LIMIT 500"#,
            context_id.as_str(),
            client_session_id
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|r| ConversationToolCallRow {
                tool_name: r.tool_name,
                server_name: r.server_name,
                state: r.state,
                source: r.source,
                execution_status: r.execution_status,
                execution_time_ms: r.execution_time_ms,
                occurred_at: r.occurred_at,
                artifact_id: r.artifact_id,
                artifact_type: r.artifact_type,
                artifact_title: r.artifact_title,
                artifact_kind: r.artifact_kind,
                input_summary: r.input_summary,
                is_builtin: r.is_builtin,
                is_structured: r.is_structured,
                payload_bytes: r.payload_bytes,
                is_error: r.is_error,
                error_message: r.error_message,
                request_id: r.request_id,
            })
            .collect())
    }

    pub async fn list_conversation_decisions(
        &self,
        context_id: &ContextId,
        client_session_id: Option<&str>,
    ) -> Result<Vec<ConversationDecisionRow>, RepoError> {
        let decisions = &self.core.decisions;
        let by_context = DecisionFilter {
            context_id: Some(context_id.clone()),
            ..DecisionFilter::default()
        };
        let mut rows = decisions.list(&by_context, PLANE_CAP, 0).await?;
        if let Some(session) = client_session_id {
            let by_session = DecisionFilter {
                session_ids: Some(vec![SessionId::new(session)]),
                ..DecisionFilter::default()
            };
            rows.extend(decisions.list(&by_session, PLANE_CAP, 0).await?);
        }
        let mut seen = HashSet::new();
        rows.retain(|d| seen.insert(d.id.clone()));
        rows.sort_by_key(|d| d.created_at);
        rows.truncate(usize::try_from(PLANE_CAP).unwrap_or(0));
        Ok(rows
            .into_iter()
            .map(|d| ConversationDecisionRow {
                tool_name: d.tool_name,
                decision: d.decision.as_str().to_owned(),
                policy: d.policy,
                reason: d.reason,
                plugin_id: d.plugin_id,
                created_at: d.created_at,
                evaluated_rules: Some(d.evaluated_rules),
                tool_use_id: d.tool_use_id.map(|t| t.to_string()),
                trace_id: d.trace_id.map(|t| t.to_string()),
            })
            .collect())
    }

    pub async fn list_conversation_skills(
        &self,
        context_id: &ContextId,
    ) -> Result<Vec<ConversationSkillRow>, sqlx::Error> {
        let rows = sqlx::query!(
            r#"SELECT s.plugin_id AS "plugin_id?: PluginId", s.skill,
                  s.marketplace_id AS "marketplace_id?: MarketplaceId", s.marketplace_hash,
                  s.invocations, s.first_invoked_at
           FROM conversation_skill_facts s
           WHERE s.context_id = $1
           ORDER BY s.first_invoked_at"#,
            context_id.as_str()
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|r| ConversationSkillRow {
                plugin_id: r.plugin_id,
                skill: r.skill,
                marketplace_id: r.marketplace_id,
                marketplace_hash: r.marketplace_hash,
                invocations: r.invocations,
                first_invoked_at: r.first_invoked_at,
            })
            .collect())
    }

    pub async fn list_conversation_safety_findings(
        &self,
        context_id: &ContextId,
    ) -> Result<Vec<ConversationSafetyRow>, RepoError> {
        let ids: Vec<AiRequestId> = self
            .effective_kinds(context_id)
            .await?
            .into_keys()
            .map(AiRequestId::new)
            .collect();
        let mut findings = self.core.safety.list_for_requests(&ids).await?;
        findings.truncate(200);
        Ok(findings
            .into_iter()
            .map(|s| ConversationSafetyRow {
                phase: s.phase,
                category: s.category,
                severity: s.severity,
                scanner: s.scanner,
                blocked: s.blocked,
                created_at: s.created_at,
                request_id: s.ai_request_id.to_string(),
                excerpt: s.excerpt,
            })
            .collect())
    }
}

/// One tool call from `tool_activity` — intent, execution and result
/// folded, with the one artifact rule's verdict on it.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ConversationToolCallRow {
    pub tool_name: Option<String>,
    pub server_name: Option<String>,
    pub state: String,
    pub source: Option<String>,
    pub execution_status: Option<String>,
    pub execution_time_ms: Option<i64>,
    pub occurred_at: Option<DateTime<Utc>>,
    pub request_id: Option<String>,
    pub artifact_id: Option<ArtifactId>,
    pub artifact_type: Option<String>,
    pub artifact_title: Option<String>,
    pub artifact_kind: Option<String>,
    pub input_summary: Option<String>,
    pub is_builtin: bool,
    pub is_structured: bool,
    pub payload_bytes: Option<i32>,
    pub is_error: Option<bool>,
    pub error_message: Option<String>,
}

/// One governance decision on a tool call of the conversation.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ConversationDecisionRow {
    pub created_at: DateTime<Utc>,
    pub tool_name: String,
    pub decision: String,
    pub policy: String,
    pub reason: String,
    pub plugin_id: Option<PluginId>,
    pub tool_use_id: Option<String>,
    pub trace_id: Option<String>,
    // JSON: the chain's per-rule evaluations, shaped by each policy stage.
    pub evaluated_rules: Option<serde_json::Value>,
}

/// One skill the conversation invoked and the version served at the time.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ConversationSkillRow {
    pub skill: String,
    pub plugin_id: Option<PluginId>,
    pub marketplace_id: Option<MarketplaceId>,
    pub marketplace_hash: Option<String>,
    pub invocations: i64,
    pub first_invoked_at: DateTime<Utc>,
}

/// One safety scanner finding on a request of the conversation.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ConversationSafetyRow {
    pub created_at: DateTime<Utc>,
    pub request_id: String,
    pub phase: String,
    pub category: String,
    pub severity: String,
    pub scanner: String,
    pub blocked: bool,
    pub excerpt: Option<String>,
}
