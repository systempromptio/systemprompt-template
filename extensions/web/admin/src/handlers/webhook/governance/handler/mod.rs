//! Governance webhook entrypoint: authenticate, evaluate the policy chain, and
//! record an audit row before returning the `PreToolUse` decision.

use crate::env::AdminEnv;
use crate::repositories::AdminRepositories;

mod authn;
mod denial;
mod governed;
mod response;
use response::build_response;

use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use systemprompt::governance::authz::Decision;
use systemprompt::governance::policy::{
    AccessScope, AgentScope, AuditOrigin, AuditTarget, DecisionAudit, GovernanceEngine,
    GovernedInput, GovernedTarget, PolicyRequest, PrincipalSnapshot,
};
use systemprompt::identifiers::{CallId, ClientId, PluginId, SessionId, UserId};
use systemprompt::traits::ConfigWatch;

use crate::authz::AccountStanding;
use crate::types::webhook::{GovernQuery, HookEventPayload};

use super::types::AuthDenialParams;

use authn::{authenticate_request, deny_for_auth_failure};
pub(crate) use denial::UnauthenticatedAuditGate;
use denial::{spawn_auth_denial, spawn_user_denial};
use governed::{governed_input, governed_target};


// Why: the hook payload's agent id is asserted by the caller, not verified
// from the credential, so it is never recorded: core's audit snapshot carries
// verified identity only, and `agent_id` stays empty for a hook call.
pub(super) const fn principal_snapshot(
    user_id: UserId,
    session_id: SessionId,
    agent_scope: AccessScope,
    client_id: Option<ClientId>,
) -> PrincipalSnapshot {
    PrincipalSnapshot {
        user_id,
        session_id,
        agent_session: None,
        agent_id: None,
        agent_scope,
        client_id,
        caller_purpose: None,
    }
}

fn response_event(payload: &HookEventPayload) -> &'static str {
    if payload.prompt().is_some() {
        "UserPromptSubmit"
    } else {
        "PreToolUse"
    }
}

// Why: the access scope must resolve to a live account before the chain
// runs; an unavailable answer is a denial, never a default.
async fn resolve_access_scope(
    repos: &AdminRepositories,
    user_id: &UserId,
    denial: &AuthDenialParams<'_>,
) -> Result<AccountStanding, &'static str> {
    match crate::authz::account_standing(repos, user_id).await {
        Ok(
            standing @ AccountStanding {
                scope: AccessScope::Admin | AccessScope::User,
                ..
            },
        ) => Ok(standing),
        result => {
            tracing::warn!(?result, %user_id, "authorization_unavailable: active account");
            spawn_user_denial(
                denial,
                user_id.clone(),
                denial.session_id.clone(),
                "Active account authorization unavailable",
            );
            Err("Active account authorization unavailable")
        },
    }
}

struct Governed<'a> {
    target: &'a GovernedTarget,
    input: &'a GovernedInput,
    session_id: &'a SessionId,
    user_id: UserId,
    client_id: Option<ClientId>,
    access_scope: AccessScope,
    roles: Vec<String>,
    plugin_id: Option<&'a PluginId>,
}

// Why: one POST is one call, and this hook is the only point that sees it —
// an out-of-process agent has no second enforcement point to inherit from.
async fn evaluate_and_record(
    repos: &AdminRepositories,
    engine: &GovernanceEngine,
    governed: Governed<'_>,
) -> Result<Decision, &'static str> {
    let call_id = CallId::generate();
    let evaluation = engine
        .charge_and_evaluate(PolicyRequest {
            target: governed.target.clone(),
            agent_scope: AgentScope::User {
                user_id: governed.user_id.clone(),
            },
            access_scope: governed.access_scope,
            roles: &governed.roles,
            session_id: governed.session_id,
            user_id: &governed.user_id,
            input: governed.input,
            call_id: &call_id,
        })
        .await;
    // Why: the tool-call webhook carries no conversational context; only the
    // gateway path knows one. The harness session is client-chosen, so the
    // derivation is owner-scoped, matching the gateway's.
    let context_id = systemprompt::identifiers::ContextId::derived_from_owned_session(
        &governed.user_id,
        governed.session_id.as_str(),
    );
    let audit = DecisionAudit {
        id: uuid::Uuid::new_v4().to_string(),
        call_id,
        origin: AuditOrigin::Governed,
        decision: evaluation.decision.clone(),
        principal: principal_snapshot(
            governed.user_id,
            governed.session_id.clone(),
            governed.access_scope,
            governed.client_id,
        ),
        target: AuditTarget {
            tool_name: systemprompt::identifiers::McpToolName::new(governed.target.as_str()),
            plugin_id: governed.plugin_id.cloned(),
            tool_use_id: None,
        },
        chain: evaluation.chain,
        approver: None,
        act_chain: Vec::new(),
        context_id: Some(context_id),
        trace_id: Some(systemprompt::identifiers::TraceId::generate()),
    };
    repos
        .governance
        .record_decision(&audit)
        .await
        .map_err(|error| {
            tracing::error!(%error, "Governance audit unavailable; denying execution");
            "Governance audit unavailable"
        })?;
    Ok(evaluation.decision)
}

#[expect(
    clippy::too_many_arguments,
    reason = "axum extractor list; the router decides the arity, not this signature"
)]
pub(crate) async fn govern_tool_use(
    State(repos): State<Arc<AdminRepositories>>,
    Extension(users): Extension<Arc<dyn systemprompt::traits::UserProvider>>,
    Extension(governance): Extension<ConfigWatch<GovernanceEngine>>,
    Extension(env): Extension<AdminEnv>,
    Extension(audit_gate): Extension<Arc<UnauthenticatedAuditGate>>,
    headers: HeaderMap,
    Query(query): Query<GovernQuery>,
    // JSON: protocol boundary — the third-party hook envelope, parsed into typed
    // events by `HookEventPayload::from_value` after the raw copy is retained
    Json(raw): Json<serde_json::Value>,
) -> Response {
    // Why: lint-ok: http-error — a hook answers 200 with a decision; an error
    // status reads as "hook unavailable" and lets the call through
    let (payload, _warnings) = HookEventPayload::from_value(raw);

    let target = governed_target(&payload);
    let input = governed_input(&payload);
    // Why: echo the caller's event back so a `UserPromptSubmit` gate is not handed
    // a `PreToolUse` envelope it would have to ignore.
    let response_event = response_event(&payload);
    let session_id = SessionId::new(payload.session_id());
    let plugin_id = query.plugin_id.as_ref();
    let denial_params = AuthDenialParams {
        repos: &repos,
        session_id: &session_id,
        tool_name: target.as_str(),
        hook_event_name: response_event,
        plugin_id,
        users: &users,
        headers: &headers,
        tasks: env.tasks(),
        audit_gate: &audit_gate,
    };

    let principal = match authenticate_request(&env, &headers, &denial_params).await {
        Ok(p) => p,
        Err(e) => return e.into_response(),
    };
    if let Err(reason) = payload.validate_ingestion() {
        return build_response(&deny_for_auth_failure(&reason.to_string()), response_event);
    }
    if let Err(error) = repos
        .dashboard
        .assert_ingestion_owner(&session_id, &principal.user_id)
        .await
    {
        tracing::error!(%error, "Hook identity binding failed");
        return build_response(
            &deny_for_auth_failure("Session binding unavailable"),
            response_event,
        );
    }
    let standing = match resolve_access_scope(&repos, &principal.user_id, &denial_params).await {
        Ok(standing) => standing,
        Err(reason) => return build_response(&deny_for_auth_failure(reason), response_event),
    };

    let governed = Governed {
        target: &target,
        input: &input,
        session_id: &session_id,
        user_id: principal.user_id,
        client_id: principal.client_id,
        access_scope: standing.scope,
        roles: standing.roles,
        plugin_id,
    };
    let engine = governance.get();
    match evaluate_and_record(&repos, &engine, governed).await {
        Ok(decision) => build_response(&decision, response_event),
        Err(reason) => build_response(&deny_for_auth_failure(reason), response_event),
    }
}
