//! `GET /api/public/hooks/decisions`: the signed-in user's own governance
//! decisions, newest first, read from the rows the govern hook records.
//!
//! Authenticated by the caller's bearer token: the hook audiences, plus the
//! bridge audience the desktop app's own session token carries. The user is
//! the token's verified subject, so a caller reads only their own rows.

use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::{Extension, Json};
use systemprompt::governance::authz::UserGovernanceDecisionRow;
use systemprompt::identifiers::{McpToolName, NativeSessionId, SessionId, UserId};
use systemprompt::models::auth::JwtAudience;
use systemprompt::models::bridge::governance_decisions::{
    DecisionVerdict, GovernanceDecisionList, GovernanceDecisionQuery, GovernanceDecisionView,
};

use crate::env::AdminEnv;
use crate::error::{AdminError, AdminResult};
use crate::handlers::webhook::helpers::{WEBHOOK_AUDIENCES, extract_bearer_token};
use crate::repositories::AdminRepositories;

fn view(row: UserGovernanceDecisionRow) -> Option<GovernanceDecisionView> {
    let Some(verdict) = DecisionVerdict::parse(&row.decision) else {
        tracing::warn!(id = %row.id, decision = %row.decision, "a decision row names no known verdict");
        return None;
    };
    let Ok(tool_name) = McpToolName::try_new(row.tool_name) else {
        tracing::warn!(id = %row.id, "a decision row names no valid tool");
        return None;
    };
    Some(GovernanceDecisionView {
        id: row.id,
        session_id: NativeSessionId::new(row.session_id.as_str()),
        tool_name,
        verdict,
        policy: row.policy,
        reason: row.reason,
        trace_id: row.trace_id,
        decided_at: row.created_at,
    })
}

// Why: the desktop app reads with its session JWT (audience bridge + mcp), not
// a hook token, and the hook audiences alone refused it. The read is scoped to
// the verified subject, so admitting bridge here widens no hook token's reach.
async fn authenticate_reader(env: &AdminEnv, headers: &HeaderMap) -> AdminResult<UserId> {
    let token = extract_bearer_token(headers)
        .ok_or_else(|| AdminError::Unauthorized("Missing Authorization header".to_owned()))?;
    let mut audiences = WEBHOOK_AUDIENCES.to_vec();
    audiences.push(JwtAudience::Resource("plugin".to_owned()));
    audiences.push(JwtAudience::Bridge);
    let (context, _) = crate::services::auth::verify_bearer(env, token, &audiences).await?;
    Ok(context.user_id)
}

pub(crate) async fn list_governance_decisions(
    State(repos): State<Arc<AdminRepositories>>,
    Extension(env): Extension<AdminEnv>,
    headers: HeaderMap,
    Query(query): Query<GovernanceDecisionQuery>,
) -> AdminResult<Json<GovernanceDecisionList>> {
    let user_id = authenticate_reader(&env, &headers).await?;
    let session_id = query
        .session_id
        .as_ref()
        .map(|session| SessionId::new(session.as_str()));
    let rows = repos
        .governance
        .list_user_governance_decisions(
            &user_id,
            session_id.as_ref(),
            query.before,
            i64::from(query.bounded_limit()),
        )
        .await
        .map_err(|error| AdminError::Internal(Box::new(error)))?;
    Ok(Json(GovernanceDecisionList {
        decisions: rows.into_iter().filter_map(view).collect(),
    }))
}
