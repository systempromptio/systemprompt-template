//! Per-user gateway catalog and defense-in-depth detector.
//!
//! Real enforcement happens in core via the `AuthzDecisionHook` (template's
//! `/govern/authz` webhook). This module provides two redundant surfaces:
//!
//! * [`for_user_handler`] — `GET /api/admin/gateway/catalog/for-user/{user_id}`
//!   filters the catalog to routes the user can see, reducing UI clutter.
//! * [`detect_handler`] — sweeps recent `ai_requests` and writes
//!   `governance_decisions` rows for any request that should not have been
//!   allowed. Acts as a redundancy check that core enforcement actually fired.

use crate::env::AdminEnv;

use std::sync::Arc;

use axum::Json;
use axum::extract::{Extension, Path, State};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use systemprompt::governance::authz::EntityRef;
use systemprompt::governance::authz::resolver::ResolveInput;
use systemprompt::identifiers::{RouteId, UserId};

use crate::authz::{dimensions, subject_attributes_for};
use crate::error::{AdminError, AdminResult};
use crate::repositories;
use crate::repositories::config::acl_detect;
use crate::repositories::config::gateway_acl::{self, Decision};

use crate::repositories::AdminRepositories;
use crate::types::{GatewayRouteView, UserContext};

#[derive(Debug, Serialize)]
pub(crate) struct CatalogEntry {
    pub id: String,
    pub model_pattern: String,
    pub provider: String,
    pub upstream_model: Option<String>,
}

#[derive(Debug, Serialize)]
pub(crate) struct CatalogResponse {
    pub user_id: UserId,
    pub routes: Vec<CatalogEntry>,
}

pub(crate) async fn for_user_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Extension(env): Extension<AdminEnv>,
    Extension(user_ctx): Extension<UserContext>,
    Path(user_id): Path<String>,
) -> AdminResult<Response> {
    let user_id = UserId::new(user_id);
    if !user_ctx.is_console && user_ctx.user_id != user_id {
        return Err(AdminError::Forbidden("Forbidden".to_owned()));
    }
    // Why: the per-user catalog is what a client UI renders, so it lists only
    // routes whose provider is advertised. A `surface: backend` provider is
    // reachable through an upstream rewrite and never by name.
    let routes = repositories::config::gateway::client_facing_routes_from_services(&env)
        .map_err(AdminError::internal)?;

    let user_roles = repos
        .users
        .find_user_access_profile(&user_id)
        .await?
        .ok_or_else(|| AdminError::NotFound("User not found".to_owned()))?
        .roles;

    let routes = collect_allowed_routes(&env, &repos, &routes, &user_id, &user_roles).await?;
    Ok(Json(CatalogResponse { user_id, routes }).into_response())
}

async fn collect_allowed_routes(
    env: &AdminEnv,
    repos: &AdminRepositories,
    routes: &[GatewayRouteView],
    user_id: &UserId,
    user_roles: &[String],
) -> AdminResult<Vec<CatalogEntry>> {
    let attributes = subject_attributes_for(env.subjects(), user_id).await?;
    let dimensions = dimensions(env.subjects())?;
    let mut allowed = Vec::with_capacity(routes.len());
    for route in routes {
        let route_id = RouteId::new(route.id.clone());
        let rules = repos.config.list_rules_for_route(&route_id).await?;
        let default_included = repos
            .config
            .find_entity(&route_id)
            .await
            .unwrap_or_else(|e| {
                tracing::error!(error = %e, %route_id, "Failed to load catalog entity");
                None
            })
            .map(|e| e.default_included);
        let entity = EntityRef::GatewayRoute(route_id);
        // Why: `permits` rather than a match on `Allow`, so a warn-mode verdict
        // shows the route instead of silently hiding it. The rule resolver does
        // not warn today, but a catalog that disagreed with what the gateway
        // will actually serve is the worst failure this listing can have.
        if gateway_acl::resolve(ResolveInput {
            entity: &entity,
            rules: &rules,
            user_id,
            user_roles,
            default_included,
            parents: &[],
            attributes: &attributes,
            dimensions: &dimensions,
        })
        .permits()
        {
            allowed.push(CatalogEntry {
                id: route.id.clone(),
                model_pattern: route.model_pattern.clone(),
                provider: route.provider.clone(),
                upstream_model: route.upstream_model.clone(),
            });
        }
    }
    Ok(allowed)
}

#[derive(Debug, serde::Deserialize)]
pub(crate) struct DetectQuery {
    #[serde(default = "default_since_minutes")]
    pub since_minutes: i64,
}

const fn default_since_minutes() -> i64 {
    60
}

#[derive(Debug, Serialize)]
pub(crate) struct DetectResponse {
    pub emitted: usize,
    pub since_minutes: i64,
}

// Why: detection is admin-triggered rather than scheduled, so decisions for
// denied combinations only appear once someone runs it.
pub(crate) async fn detect_handler(
    Extension(env): Extension<AdminEnv>,
    State(repos): State<Arc<AdminRepositories>>,
    Extension(user_ctx): Extension<UserContext>,
    axum::extract::Query(query): axum::extract::Query<DetectQuery>,
) -> AdminResult<Response> {
    // Why: `admin`, not `is_console`. Detection writes governance decision
    // rows; it is a mutation wearing a GET.
    if !user_ctx.is_admin {
        return Err(AdminError::Forbidden("Admin only".to_owned()));
    }
    let routes = repositories::config::gateway::dispatchable_routes_from_services(&env)
        .map_err(AdminError::internal)?;
    let emitted = detect_after_the_fact(&env, &repos, &routes, query.since_minutes).await?;
    Ok(Json(DetectResponse {
        emitted,
        since_minutes: query.since_minutes,
    })
    .into_response())
}

#[derive(Debug, Serialize)]
struct AclDetectAudit<'a> {
    ai_request_id: &'a str,
    model: &'a str,
    matched_route_id: &'a str,
    reason: &'a systemprompt::governance::authz::DenyReason,
}

pub(crate) async fn detect_after_the_fact(
    env: &AdminEnv,
    repos: &AdminRepositories,
    routes: &[GatewayRouteView],
    since_minutes: i64,
) -> Result<usize, sqlx::Error> {
    let rows = repos
        .config
        .list_recent_unrejected_requests(since_minutes)
        .await?;
    let dimensions = dimensions(env.subjects())?;

    let mut emitted = 0usize;
    for row in rows {
        let Some(route) = repositories::config::gateway::find_matching_route(routes, &row.model)
        else {
            continue;
        };
        let Some(profile) = repos.users.find_user_access_profile(&row.user_id).await? else {
            continue;
        };
        let user_roles = profile.roles;
        let attributes = subject_attributes_for(env.subjects(), &UserId::new(&row.user_id)).await?;
        let route_id = RouteId::new(route.id.clone());
        let rules = repos.config.list_rules_for_route(&route_id).await?;
        let default_included = repos
            .config
            .find_entity(&route_id)
            .await?
            .map(|e| e.default_included);
        let entity = EntityRef::GatewayRoute(route_id);
        let uid = UserId::new(&row.user_id);
        if let Decision::Deny { reason } = gateway_acl::resolve(ResolveInput {
            entity: &entity,
            rules: &rules,
            user_id: &uid,
            user_roles: &user_roles,
            default_included,
            parents: &[],
            attributes: &attributes,
            dimensions: &dimensions,
        }) {
            let decision_id = uuid::Uuid::new_v4().to_string();
            let reason_str = reason.to_string();
            let session_id = row
                .session_id
                .as_ref()
                .map(|s| s.as_str().to_owned())
                .unwrap_or_default();
            // JSON: JSONB column — `governance_decisions.evaluated_rules`,
            // serialized from the typed `AclDetectAudit` below
            let evaluated = serde_json::to_value(AclDetectAudit {
                ai_request_id: &row.id,
                model: &row.model,
                matched_route_id: &route.id,
                reason: &reason,
            })
            .map_err(|error| sqlx::Error::Encode(Box::new(error)))?;
            repos
                .config
                .insert_gateway_acl_decision(acl_detect::GatewayAclDecision {
                    decision_id: &decision_id,
                    user_id: row.user_id.as_str(),
                    session_id: &session_id,
                    model: &row.model,
                    agent_scope: "inference",
                    // Why: `governance_decisions.decision` is constrained to
                    // `allow`/`deny`. What makes this row a redundancy check
                    // rather than live enforcement is `policy = gateway_acl`
                    // and `actor_id = gateway_acl_detector`, both set below.
                    decision: "deny",
                    reason: &reason_str,
                    evaluated_rules: &evaluated,
                })
                .await?;
            emitted += 1;
        }
    }
    Ok(emitted)
}
