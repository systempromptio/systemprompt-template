//! The audit row for a call refused before authentication resolved a user.

use std::sync::Arc;

use axum::http::{HeaderMap, header};
use systemprompt::governance::policy::{
    AuditOrigin, AuditTarget, ChainEntryOutcome, ChainEntryResult, DecisionAudit,
};
use systemprompt::identifiers::CallId;
use systemprompt::traits::SessionAnalytics;

use systemprompt::governance::policy::AccessScope;

use super::super::types::AuthDenialParams;
use super::authn::deny_for_auth_failure;
use super::principal_snapshot;

fn header_str(headers: &HeaderMap, name: header::HeaderName) -> Option<String> {
    headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(ToOwned::to_owned)
}

pub(super) fn spawn_auth_denial(params: &AuthDenialParams<'_>, reason: &str) {
    let repos = Arc::clone(params.repos);
    let reason = reason.to_owned();
    let session_id = params.session_id.clone();
    let tool_name = params.tool_name.to_owned();
    let plugin_id = params.plugin_id.cloned();
    let users = Arc::clone(params.users);
    let headers = params.headers.clone();

    params
        .tasks
        .spawn("governance.auth_denial_audit", async move {
            let analytics = SessionAnalytics {
                user_agent: header_str(&headers, header::USER_AGENT),
                preferred_locale: header_str(&headers, header::ACCEPT_LANGUAGE),
                ..SessionAnalytics::default()
            };
            let user_id = match users
                .create_anonymous(&analytics.compute_fingerprint())
                .await
            {
                Ok(user) => user.id,
                Err(e) => {
                    tracing::error!(
                        target: "governance.audit.write_failed",
                        error = %e,
                        session_id = %session_id,
                        "could not resolve anonymous principal; auth-denial audit dropped",
                    );
                    return;
                },
            };
            let audit = DecisionAudit {
                id: uuid::Uuid::new_v4().to_string(),
                call_id: CallId::generate(),
                origin: AuditOrigin::Governed,
                decision: deny_for_auth_failure(&reason),
                principal: principal_snapshot(
                    user_id,
                    session_id.clone(),
                    AccessScope::Unknown,
                    None,
                ),
                target: AuditTarget {
                    tool_name: systemprompt::identifiers::McpToolName::new(tool_name),
                    plugin_id,
                    tool_use_id: None,
                },
                chain: vec![ChainEntryOutcome {
                    policy_id: systemprompt::identifiers::PolicyId::new("authentication"),
                    result: ChainEntryResult::Fail,
                    detail: reason,
                    duration_ms: 0.0,
                }],
                approver: None,
                act_chain: Vec::new(),
                context_id: None,
                trace_id: None,
            };
            if let Err(e) = repos.governance.record_decision(&audit).await {
                tracing::error!(
                    target: "governance.audit.write_failed",
                    error = %e,
                    session_id = %session_id,
                    "governance audit write failed; row dropped",
                );
            }
        });
}
