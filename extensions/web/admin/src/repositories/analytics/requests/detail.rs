//! Per-request evidence the audit-detail page shows beneath the policy chain.
//!
//! Two planes, read separately because they are written separately: the
//! governance chain is request-time and already carried by the chain
//! envelope, while the gateway's safety scanners run in both directions and
//! land in `ai_safety_findings` whether or not they blocked anything. The
//! tool-call list is the third: what the model actually asked to run.

use crate::repositories::{AnalyticsRepository, RepoError};
use chrono::{DateTime, Utc};
use systemprompt::identifiers::{AiRequestId, ArtifactId};

/// One scanner hit against a request, in either direction.
#[derive(Debug, Clone)]
pub struct SafetyFindingRow {
    pub phase: String,
    pub severity: String,
    pub category: String,
    pub scanner: String,
    pub excerpt: Option<String>,
    pub blocked: bool,
    pub created_at: DateTime<Utc>,
}

/// One tool the model asked for, in the order it asked, with the execution
/// and artifact the ledger joined to it by the client's `tool_use_id`.
#[derive(Debug, Clone)]
pub struct RequestToolCallRow {
    pub tool_name: String,
    pub sequence_number: i32,
    pub mcp_execution_id: Option<String>,
    pub artifact_id: Option<ArtifactId>,
    pub state: String,
    pub execution_status: Option<String>,
    pub is_structured: bool,
    pub created_at: DateTime<Utc>,
}

impl AnalyticsRepository {
    pub async fn list_request_safety_findings(
        &self,
        ai_request_ids: &[String],
    ) -> Result<Vec<SafetyFindingRow>, sqlx::Error> {
        sqlx::query_as!(
            SafetyFindingRow,
            r#"SELECT phase AS "phase!", severity AS "severity!", category AS "category!",
                  scanner AS "scanner!", excerpt, blocked AS "blocked!",
                  created_at AS "created_at!"
           FROM ai_safety_findings
           WHERE ai_request_id = ANY($1)
           ORDER BY created_at ASC
           LIMIT 200"#,
            ai_request_ids
        )
        .fetch_all(&self.pool)
        .await
    }

    // Why: a call the ledger has no row for is one the model asked for and nothing
    // executed — `intended`. The ledger is the MCP member's, so a build without
    // that member reads every call that way.
    pub async fn list_request_tool_calls(
        &self,
        ai_request_ids: &[String],
    ) -> Result<Vec<RequestToolCallRow>, RepoError> {
        let ids: Vec<AiRequestId> = ai_request_ids.iter().map(AiRequestId::new).collect();
        let mut intents = self
            .core
            .ai_requests
            .list_tool_calls_for_requests(&ids)
            .await?;
        intents.sort_by(|a, b| {
            a.created_at
                .cmp(&b.created_at)
                .then(a.sequence_number.cmp(&b.sequence_number))
        });
        intents.truncate(200);
        #[cfg(feature = "mcp")]
        let ledger: std::collections::HashMap<
            String,
            systemprompt::mcp::repository::ToolCallLedgerEntry,
        > = self
            .core
            .ledger
            .list_for_intents(&intents.iter().map(|i| i.id.clone()).collect::<Vec<_>>())
            .await?
            .into_iter()
            .map(|e| (e.intent_id.clone(), e))
            .collect();
        Ok(intents
            .into_iter()
            .map(|i| {
                let row = RequestToolCallRow {
                    tool_name: i.tool_name.to_string(),
                    sequence_number: i.sequence_number,
                    mcp_execution_id: None,
                    artifact_id: None,
                    state: "intended".to_owned(),
                    execution_status: None,
                    is_structured: false,
                    created_at: i.created_at,
                };
                #[cfg(feature = "mcp")]
                let row = match ledger.get(&i.id) {
                    Some(entry) => RequestToolCallRow {
                        mcp_execution_id: entry.mcp_execution_id.as_ref().map(ToString::to_string),
                        artifact_id: entry.artifact_id.clone(),
                        state: entry.state.clone(),
                        execution_status: entry.execution_status.clone(),
                        is_structured: entry.is_structured,
                        ..row
                    },
                    None => row,
                };
                row
            })
            .collect())
    }
}
