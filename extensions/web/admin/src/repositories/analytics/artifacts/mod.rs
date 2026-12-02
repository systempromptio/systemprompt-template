//! One artifact, read for `/admin/artifacts/{artifact_id}` and its preview.
//!
//! The list pages read `repositories::analysis::tools` (the `tool_activity`
//! view); this module reads the artifact through core's MCP repositories with
//! its stored body, execution and scanner findings, the ledger row and artifact
//! verdict from `tool_activity`, and the governance decision keyed to the call.

use chrono::{DateTime, Utc};
use systemprompt::governance::authz::{DecisionFilter, DecisionRow};
use systemprompt::identifiers::{ArtifactId, ContextId, McpExecutionId, SessionId, UserId};
pub use systemprompt::mcp::repository::ArtifactFindingRecord as ArtifactFindingRow;
use systemprompt::mcp::repository::McpArtifactRecord;

use crate::repositories::{AnalyticsRepository, RepoError};

/// The artifact row with everything the detail page shows beside it.
#[derive(Debug, Clone)]
pub struct ArtifactDetail {
    pub artifact_id: ArtifactId,
    pub mcp_execution_id: McpExecutionId,
    pub ai_tool_call_id: Option<String>,
    pub request_id: Option<String>,
    pub user_id: Option<UserId>,
    pub user_label: Option<String>,
    pub session_id: Option<SessionId>,
    pub context_id: Option<ContextId>,
    pub trace_id: Option<String>,
    pub tool_name: Option<String>,
    pub server_name: String,
    pub artifact_type: String,
    pub artifact_title: Option<String>,
    pub source: String,
    pub last_seen_source: Option<String>,
    pub correlation: Option<String>,
    pub client_kind: Option<String>,
    pub is_structured: bool,
    pub has_ui_resource: bool,
    pub is_error: bool,
    pub payload_bytes: Option<i32>,
    pub payload_sha256: Option<String>,
    pub secret_redactions: i32,
    // JSON: the stored artifact body, typed per `artifact_type`.
    pub body: Option<serde_json::Value>,
    pub execution_status: Option<String>,
    pub execution_time_ms: Option<i32>,
    pub error_message: Option<String>,
    pub intended_at: Option<DateTime<Utc>>,
    pub artifact_kind: Option<String>,
    pub input_summary: Option<String>,
    pub is_builtin: bool,
    pub governance_decision_id: Option<String>,
    pub governance_decision: Option<String>,
    pub skill: Option<String>,
    pub created_at: DateTime<Utc>,
    pub findings: Vec<ArtifactFindingRow>,
}

impl AnalyticsRepository {
    // Why: the latest decision keyed to the artifact's tool call, read from the
    // decisions of its session and trace.
    async fn call_decision(&self, a: &McpArtifactRecord) -> Result<Option<DecisionRow>, RepoError> {
        let (Some(call_id), Some(session)) = (&a.ai_tool_call_id, &a.session_id) else {
            return Ok(None);
        };
        let mut sessions = vec![session.clone()];
        sessions.extend(a.trace_id.as_ref().map(|t| SessionId::new(t.as_str())));
        let in_call = DecisionFilter {
            session_ids: Some(sessions),
            ..DecisionFilter::default()
        };
        Ok(self
            .core
            .decisions
            .list(&in_call, 1_000, 0)
            .await?
            .into_iter()
            .find(|d| {
                d.tool_use_id
                    .as_ref()
                    .is_some_and(|t| t.as_str() == call_id.as_str())
            }))
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one artifact assembled from five core reads and the tool ledger"
    )]
    pub async fn find_artifact(
        &self,
        artifact_id: &ArtifactId,
    ) -> Result<Option<ArtifactDetail>, RepoError> {
        let Some(a) = self.core.artifacts.find_visible(artifact_id, None).await? else {
            return Ok(None);
        };
        let call = sqlx::query!(
            r#"SELECT t.request_id, t.correlation, t.client_kind, t.intended_at, t.artifact_kind,
                  t.input_summary, COALESCE(t.is_builtin, false) AS "is_builtin!",
                  (SELECT s.skill FROM analysis_skill_events s
                    WHERE s.user_id = $2 AND s.session_id = COALESCE(t.execution_trace_id, $3)
                      AND s.invoked_at <= $4
                    ORDER BY s.invoked_at DESC LIMIT 1) AS skill
             FROM tool_activity t WHERE t.artifact_id = $1 LIMIT 1"#,
            artifact_id.as_str(),
            a.user_id.as_ref().map(UserId::as_str),
            a.session_id.as_ref().map(SessionId::as_str),
            a.created_at,
        )
        .fetch_optional(&self.pool)
        .await?;
        let execution = self.core.tool_usage.find_by_id(&a.mcp_execution_id).await?;
        let body = match a.payload_sha256.as_deref() {
            Some(sha) => self
                .core
                .artifact_payloads
                .find_payload(sha)
                .await?
                .map(|p| p.body),
            None => None,
        };
        let user_label = match &a.user_id {
            Some(id) => self
                .core
                .display_names(std::slice::from_ref(id))
                .await?
                .remove(id),
            None => None,
        };
        let decision = self.call_decision(&a).await?;
        let findings = self
            .core
            .artifact_findings
            .list_for_artifact(artifact_id)
            .await?;
        let call = call.as_ref();
        Ok(Some(ArtifactDetail {
            artifact_id: a.artifact_id,
            mcp_execution_id: a.mcp_execution_id,
            ai_tool_call_id: a.ai_tool_call_id.map(|c| c.to_string()),
            request_id: call.and_then(|c| c.request_id.clone()),
            user_id: a.user_id,
            user_label,
            session_id: a.session_id,
            context_id: a.context_id,
            trace_id: a.trace_id.map(|t| t.to_string()),
            tool_name: a.tool_name.map(|t| t.to_string()),
            server_name: a.server_name.to_string(),
            artifact_type: a.artifact_type,
            artifact_title: a.title,
            source: a.source,
            last_seen_source: a.last_seen_source,
            correlation: call.and_then(|c| c.correlation.clone()),
            client_kind: call.and_then(|c| c.client_kind.clone()),
            is_structured: a.is_structured,
            has_ui_resource: a.has_ui_resource,
            is_error: a.is_error,
            payload_bytes: a.payload_bytes,
            payload_sha256: a.payload_sha256,
            secret_redactions: a.secret_redactions,
            body,
            execution_status: execution.as_ref().map(|x| x.status.as_str().to_owned()),
            execution_time_ms: execution.as_ref().and_then(|x| x.execution_time_ms),
            error_message: execution.and_then(|x| x.error_message),
            intended_at: call.and_then(|c| c.intended_at),
            artifact_kind: call.and_then(|c| c.artifact_kind.clone()),
            input_summary: call.and_then(|c| c.input_summary.clone()),
            is_builtin: call.is_some_and(|c| c.is_builtin),
            governance_decision_id: decision.as_ref().map(|d| d.id.to_string()),
            governance_decision: decision.map(|d| d.decision.as_str().to_owned()),
            skill: call.and_then(|c| c.skill.clone()),
            created_at: a.created_at,
            findings,
        }))
    }
}
