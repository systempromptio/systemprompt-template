//! HTTP handlers for user administration.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Extension, Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use systemprompt::models::auth::JwtAudience;

use systemprompt::identifiers::{Email, UserId};

use crate::activity::{ActivityEntity, NewActivity};
use crate::env::AdminEnv;
use crate::error::{AdminError, AdminResult};
use crate::repositories;
use crate::types::{EventsQuery, UpdateUserRequest, UserContext, UsersQuery};

use super::responses::{EventsListResponse, UsersListResponse};
use crate::repositories::AdminRepositories;

pub(crate) async fn extract_user_from_cookie(
    env: &AdminEnv,
    headers: &HeaderMap,
) -> Result<crate::types::CookieSession, AdminError> {
    extract_user_with_audiences(env, headers, &[JwtAudience::Api]).await
}

// Why: The token accessors core calls to mint a downstream bearer are reached
// with whatever credential the caller already holds, and a bridge-forwarded
// token carries `Mcp`, not `Api`. Widening happens here rather than in
// `extract_user_from_cookie` so the browser-session path keeps its single
// audience.
#[cfg(feature = "mcp")]
pub(crate) async fn extract_mcp_accessor_user(
    env: &AdminEnv,
    headers: &HeaderMap,
) -> Result<crate::types::CookieSession, AdminError> {
    extract_user_with_audiences(
        env,
        headers,
        &[JwtAudience::Api, JwtAudience::Mcp, JwtAudience::Bridge],
    )
    .await
}

async fn extract_user_with_audiences(
    env: &AdminEnv,
    headers: &HeaderMap,
    audiences: &[JwtAudience],
) -> Result<crate::types::CookieSession, AdminError> {
    let token = extract_token_from_headers(headers)?;
    session_from_token(env, &token, audiences)
        .await
        .map(|(session, _)| session)
}

pub(crate) async fn session_from_token(
    env: &AdminEnv,
    token: &str,
    audiences: &[JwtAudience],
) -> Result<(crate::types::CookieSession, i64), AdminError> {
    let (context, user) = crate::services::auth::verify_bearer(env, token, audiences).await?;
    crate::types::NotSignedIn::refuse_token(context.user_type)
        .map_err(AdminError::unauthenticated)?;
    let email = Email::try_new(user.email).map_err(AdminError::unauthenticated)?;
    let session = crate::types::CookieSession {
        user_id: context.user_id,
        username: user.name,
        email,
        session_id: Some(context.session_id),
    };
    Ok((session, context.exp))
}

pub(crate) fn extract_token_from_headers(headers: &HeaderMap) -> Result<String, AdminError> {
    if let Some(auth) = headers.get("authorization").and_then(|v| v.to_str().ok())
        && let Some(token) = auth
            .strip_prefix("Bearer ")
            .or_else(|| auth.strip_prefix("bearer "))
    {
        let t = token.trim();
        if !t.is_empty() {
            return Ok(t.to_owned());
        }
    }

    let cookie_header = headers
        .get("cookie")
        .ok_or_else(|| AdminError::Unauthorized("No cookie or Authorization header".to_owned()))?
        .to_str()
        .map_err(AdminError::unauthenticated)?;

    let token = cookie_header
        .split(';')
        .find_map(|c| c.trim().strip_prefix("access_token="))
        .ok_or_else(|| {
            AdminError::Unauthorized("No access_token cookie or Authorization: Bearer".to_owned())
        })?;

    if token.is_empty() {
        return Err(AdminError::Unauthorized(
            "Empty access_token cookie".to_owned(),
        ));
    }
    Ok(token.to_owned())
}

pub(crate) async fn dashboard_handler(
    State(repos): State<Arc<AdminRepositories>>,
) -> AdminResult<Response> {
    let data = repos
        .dashboard
        .get_dashboard_data(repositories::dashboard::DashboardWindows {
            chart_interval: "7 days",
            chart_bucket: "4 hours",
            traffic_range: "today",
            content_range: "7d",
        })
        .await?;
    Ok(Json(data).into_response())
}

pub(crate) async fn list_users_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Extension(user_ctx): Extension<UserContext>,
    Query(query): Query<UsersQuery>,
) -> AdminResult<Response> {
    let request = repositories::scope::ScopeRequest::from_query(
        &user_ctx,
        query.group.as_deref(),
        query.project.as_deref(),
    );
    let scope = repos.scope.get_subject_scope(&request).await?;
    let users = repos.users.list_users(&scope).await?;
    Ok(Json(UsersListResponse { users }).into_response())
}

pub(crate) async fn user_detail_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Path(user_id_raw): Path<String>,
) -> AdminResult<Response> {
    let user_id = UserId::new(user_id_raw);
    let detail = repos
        .users
        .find_user_detail(&user_id)
        .await?
        .ok_or_else(|| AdminError::NotFound("User not found".to_owned()))?;
    Ok(Json(detail).into_response())
}

pub(crate) async fn user_usage_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Path(user_id_raw): Path<String>,
) -> AdminResult<Response> {
    let user_id = UserId::new(user_id_raw);
    let events = repos.users.list_user_usage(&user_id).await?;
    Ok(Json(EventsListResponse { events }).into_response())
}

pub(crate) async fn update_user_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Extension(user_ctx): Extension<UserContext>,
    Path(user_id_raw): Path<String>,
    Json(body): Json<UpdateUserRequest>,
) -> AdminResult<Response> {
    let user_id = UserId::new(user_id_raw);
    if !user_ctx.is_admin {
        return Err(AdminError::Forbidden("Admin access required".to_owned()));
    }
    let user = repos
        .users
        .update_user(&user_id, &body)
        .await?
        .ok_or_else(|| AdminError::NotFound("User not found".to_owned()))?;
    let p = Arc::clone(&repos);
    let uid = user_ctx.user_id.clone();
    let target_user_id = user.user_id.clone();
    let name = user
        .display_name
        .clone()
        .unwrap_or_else(|| user.user_id.as_str().to_owned());
    tokio::spawn(async move {
        p.users
            .record(NewActivity::entity_updated(
                &uid,
                ActivityEntity::User,
                target_user_id.as_str(),
                &name,
            ))
            .await;
    });
    Ok(Json(user).into_response())
}

pub(crate) async fn delete_user_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Extension(user_ctx): Extension<UserContext>,
    Path(user_id_raw): Path<String>,
) -> AdminResult<Response> {
    let user_id = UserId::new(user_id_raw);
    if !user_ctx.is_admin {
        return Err(AdminError::Forbidden("Admin access required".to_owned()));
    }
    if !repos.users.delete_user(&user_id).await? {
        return Err(AdminError::NotFound("User not found".to_owned()));
    }
    let p = Arc::clone(&repos);
    let uid = user_ctx.user_id.clone();
    let target = user_id.clone();
    tokio::spawn(async move {
        p.users
            .record(NewActivity::entity_deleted(
                &uid,
                ActivityEntity::User,
                target.as_str(),
                target.as_str(),
            ))
            .await;
    });
    Ok(StatusCode::NO_CONTENT.into_response())
}

pub(crate) async fn list_events_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Query(query): Query<EventsQuery>,
) -> AdminResult<Response> {
    let response = repos.dashboard.list_events(&query).await?;
    Ok(Json(response).into_response())
}
