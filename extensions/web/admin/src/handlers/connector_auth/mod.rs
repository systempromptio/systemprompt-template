//! Hosted MCP consent and account actions; credentials stay in the backend.

use crate::repositories::AdminRepositories;

mod account;
mod consent;

use crate::env::AdminEnv;
use crate::error::{AdminError, AdminResult};
use crate::handlers::users::extract_mcp_accessor_user;
use crate::repositories::users::{
    connector_accounts as accounts, connector_credentials as credentials,
};
use crate::services::connector_oauth as oauth;
use axum::Router;
use axum::http::HeaderMap;
use axum::routing::{get, post};
use std::sync::Arc;
use systemprompt::identifiers::UserId;

pub(crate) fn router(repos: Arc<AdminRepositories>) -> Router {
    Router::new()
        .route("/account/connections", get(account::list))
        .route(
            "/account/connections/{provider}/disconnect",
            post(account::disconnect),
        )
        .route("/account/connections/{provider}/test", post(account::test))
        .route(
            "/account/connections/{provider}/manual-token",
            post(account::manual),
        )
        .route("/connectors/{provider}/start", get(consent::start))
        .route("/connectors/{provider}/callback", get(consent::callback))
        .route("/connectors/{provider}/token", get(consent::token))
        .layer(axum::extract::DefaultBodyLimit::max(32768))
        .with_state(repos)
}

// Why: only the gateway's credential broker may read a per-user bearer; core
// verifies the broker's call and never hands the secret to the member.
fn require_broker(env: &AdminEnv, headers: &HeaderMap) -> AdminResult<()> {
    env.broker_calls().verify(headers).map_err(|refused| {
        tracing::warn!(
            ?refused,
            "connector bearer read refused: not the credential broker"
        );
        AdminError::Forbidden("Backend credential access required".into())
    })
}

async fn live_user(
    env: &AdminEnv,
    repos: &AdminRepositories,
    headers: &HeaderMap,
    mutation: bool,
) -> AdminResult<crate::types::CookieSession> {
    // Why: Cookie mutations require an exact same-origin browser request. Bridge
    // bearer requests do not use ambient cookies and are not subject to CSRF.
    if mutation && !headers.contains_key("authorization") {
        let origin = headers
            .get("origin")
            .and_then(|h| h.to_str().ok())
            .ok_or_else(|| AdminError::Forbidden("Same-origin request required".into()))?;
        let expected = url::Url::parse(&env.config().api_external_url)
            .map_err(AdminError::internal)?
            .origin()
            .ascii_serialization();
        if origin != expected {
            return Err(AdminError::Forbidden(
                "Cross-origin account mutation rejected".into(),
            ));
        }
    }
    let user = extract_mcp_accessor_user(env, headers).await?;
    let session = user
        .session_id
        .as_ref()
        .ok_or_else(|| AdminError::Unauthorized("A live login session is required".into()))?;
    if !repos
        .users
        .is_live_session(&user.user_id, session.as_str())
        .await?
    {
        return Err(AdminError::Unauthorized(
            "Login session is no longer active".into(),
        ));
    }
    Ok(user)
}

async fn store_verified(
    env: &AdminEnv,
    repos: &AdminRepositories,
    user: &UserId,
    grant: &oauth::Grant,
) -> AdminResult<()> {
    let mut tx = repos.users.begin().await?;
    let mut row = accounts::get_locked_account(&mut tx, user, grant.provider.slug()).await?;
    if row.generation != grant.generation {
        return Err(AdminError::Conflict(
            "Connection changed during authorization; start again".into(),
        ));
    }
    credentials::store(
        &mut tx,
        user,
        grant.provider.slug(),
        &oauth::seal(env.cipher(), grant)?,
    )
    .await?;
    account::apply_verified(&mut row, grant);
    row.generation += 1;
    accounts::update_account(&mut tx, user, &row).await?;
    accounts::delete_pending(&mut tx, user, grant.provider.slug()).await?;
    tx.commit().await?;
    Ok(())
}

async fn store_pending_verification(
    env: &AdminEnv,
    repos: &AdminRepositories,
    user: &UserId,
    grant: &oauth::Grant,
) -> AdminResult<()> {
    let mut tx = repos.users.begin().await?;
    let mut row = accounts::get_locked_account(&mut tx, user, grant.provider.slug()).await?;
    if row.generation != grant.generation {
        return Err(AdminError::Conflict(
            "Connection changed during authorization; start again".into(),
        ));
    }
    credentials::store(
        &mut tx,
        user,
        grant.provider.slug(),
        &oauth::seal(env.cipher(), grant)?,
    )
    .await?;
    row.status = "verification_required".into();
    row.auth_method = Some(grant.auth_method.clone());
    row.account_id = None;
    row.account_name = None;
    row.resource_id = None;
    row.resource_name = None;
    row.verified_at = None;
    row.error_code = Some("verification_failed".into());
    row.generation += 1;
    accounts::update_account(&mut tx, user, &row).await?;
    accounts::delete_pending(&mut tx, user, grant.provider.slug()).await?;
    tx.commit().await?;
    Ok(())
}
