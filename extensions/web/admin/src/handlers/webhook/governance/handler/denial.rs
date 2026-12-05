//! The audit row for a call refused before it was governed.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::http::{HeaderMap, header};
use systemprompt::governance::policy::{
    AuditOrigin, AuditTarget, ChainEntryOutcome, ChainEntryResult, DecisionAudit,
};
use systemprompt::identifiers::{CallId, PluginId, SessionId, UserId};
use systemprompt::traits::SessionAnalytics;

use systemprompt::governance::policy::AccessScope;

use super::super::types::AuthDenialParams;
use super::authn::deny_for_auth_failure;
use super::principal_snapshot;

const UNAUTHENTICATED_ROWS_PER_WINDOW: u32 = 60;
const UNAUTHENTICATED_WINDOW: Duration = Duration::from_secs(60);

#[derive(Debug)]
struct AuditWindow {
    started: Instant,
    written: u32,
    suppressed: u32,
}

#[derive(Debug)]
pub(crate) struct UnauthenticatedAuditGate(Mutex<AuditWindow>);

impl UnauthenticatedAuditGate {
    pub(crate) fn new() -> Self {
        Self(Mutex::new(AuditWindow {
            started: Instant::now(),
            written: 0,
            suppressed: 0,
        }))
    }

    fn admit(&self) -> bool {
        let mut window = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let now = Instant::now();
        if now.duration_since(window.started) >= UNAUTHENTICATED_WINDOW {
            if window.suppressed > 0 {
                tracing::warn!(
                    target: "governance.audit.suppressed",
                    suppressed = window.suppressed,
                    recorded = window.written,
                    window_secs = UNAUTHENTICATED_WINDOW.as_secs(),
                    "unauthenticated hook calls over the audit cap were refused without a row",
                );
            }
            *window = AuditWindow {
                started: now,
                written: 0,
                suppressed: 0,
            };
        }
        if window.written < UNAUTHENTICATED_ROWS_PER_WINDOW {
            window.written = window.written.saturating_add(1);
            true
        } else {
            window.suppressed = window.suppressed.saturating_add(1);
            false
        }
    }
}

fn header_str(headers: &HeaderMap, name: header::HeaderName) -> Option<String> {
    headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(ToOwned::to_owned)
}

fn denial_audit(
    user_id: UserId,
    session_id: SessionId,
    tool_name: String,
    plugin_id: Option<PluginId>,
    reason: String,
) -> DecisionAudit {
    DecisionAudit {
        id: uuid::Uuid::new_v4().to_string(),
        call_id: CallId::generate(),
        origin: AuditOrigin::Governed,
        decision: deny_for_auth_failure(&reason),
        principal: principal_snapshot(user_id, session_id, AccessScope::Unknown, None),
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
    }
}

pub(super) fn spawn_auth_denial(params: &AuthDenialParams<'_>, reason: &str) {
    if !params.audit_gate.admit() {
        return;
    }
    let repos = Arc::clone(params.repos);
    let reason = reason.to_owned();
    let session_id = SessionId::untracked();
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
            let audit = denial_audit(user_id, session_id.clone(), tool_name, plugin_id, reason);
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

pub(super) fn spawn_user_denial(
    params: &AuthDenialParams<'_>,
    user_id: UserId,
    session_id: SessionId,
    reason: &str,
) {
    let repos = Arc::clone(params.repos);
    let audit = denial_audit(
        user_id,
        session_id,
        params.tool_name.to_owned(),
        params.plugin_id.cloned(),
        reason.to_owned(),
    );

    params
        .tasks
        .spawn("governance.auth_denial_audit", async move {
            if let Err(e) = repos.governance.record_decision(&audit).await {
                tracing::error!(
                    target: "governance.audit.write_failed",
                    error = %e,
                    session_id = %audit.principal.session_id,
                    "governance audit write failed; row dropped",
                );
            }
        });
}
