//! HTTP handlers for plugin listing and installation.

use axum::Json;
use axum::extract::{Extension, State};
use axum::response::{IntoResponse, Response};
use std::sync::Arc;

use crate::env::AdminEnv;
use crate::error::AdminResult;
use crate::handlers::shared;
use crate::types::UserContext;

use super::responses::PluginsListResponse;
use crate::repositories::AdminRepositories;

pub(crate) async fn list_plugins_handler(
    Extension(env): Extension<AdminEnv>,
    State(repos): State<Arc<AdminRepositories>>,
    Extension(user_ctx): Extension<UserContext>,
) -> AdminResult<Response> {
    let services_path = shared::get_services_path(&env);
    // Why: not a bare `?` — this reads the plugin YAML off disk, so a
    // `MarketplaceError::NotFound` means a *server-side* file is missing, not
    // that the collection the client asked for does not exist. Propagating it
    // would answer 404 on a list endpoint that is always present.
    let plugins = crate::repositories::marketplace::plugins::list_plugins_for_user(
        &env,
        &repos,
        &services_path,
        &user_ctx.user_id,
    )
    .await?;
    Ok(Json(PluginsListResponse { plugins }).into_response())
}
