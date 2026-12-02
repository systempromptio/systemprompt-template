//! `GET /api/public/hooks/decisions`: the signed-in user's own governance
//! decisions, newest first, read from the rows the govern hook records.
//!
//! Authenticated as the hooks are, by the caller's bearer token; the user is
//! the token's verified subject, so a caller reads only their own rows.

use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::{Extension, Json};
use systemprompt::governance::authz::UserGovernanceDecisionRow;
use systemprompt::identifiers::SessionId;
use systemprompt::models::bridge::governance_decisions::{
    DecisionVerdict, GovernanceDecisionList, GovernanceDecisionQuery, GovernanceDecisionView,
};

use crate::env::AdminEnv;
use crate::error::{AdminError, AdminResult};
use crate::handlers::webhook::helpers::authenticate_webhook;
use crate::repositories::AdminRepositories;

fn view(row: UserGovernanceDecisionRow) -> Option<GovernanceDecisionView> {
    let Some(verdict) = DecisionVerdict::parse(&row.decision) else {
        tracing::warn!(id = %row.id, decision = %row.decision, "a decision row names no known verdict");
        return None;
    };
    Some(GovernanceDecisionView {
        id: row.id,
        session_id: row.session_id,
        tool_name: row.tool_name,
        verdict,
        policy: row.policy,
        reason: row.reason,
        trace_id: row.trace_id,
        decided_at: row.created_at,
    })
}

pub(crate) async fn list_governance_decisions(
    State(repos): State<Arc<AdminRepositories>>,
    Extension(env): Extension<AdminEnv>,
    headers: HeaderMap,
    Query(query): Query<GovernanceDecisionQuery>,
) -> AdminResult<Json<GovernanceDecisionList>> {
    let user_id = authenticate_webhook(&env, &headers).await?;
    let session_id = query.session_id.as_deref().map(SessionId::new);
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
