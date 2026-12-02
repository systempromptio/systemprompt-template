//! `POST /admin/connectors/{provider}/reprovision` — a provider's upstream app
//! was re-created or its tenant reset, so every stored grant against it is
//! void.
//!
//! Re-creating an upstream OAuth app deletes every user's consent. Without
//! this, each user discovers it alone as a `grant_rejected` on their next tool
//! call. Resetting the whole provider in one transaction moves every account to
//! `reconnect_required` with a named reason, so the profile page explains it
//! before anyone tries a tool.

use crate::env::AdminEnv;

use std::sync::Arc;

use axum::Json;
use axum::extract::{Extension, Path, State};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::error::{AdminError, AdminResult};
use crate::repositories::AdminRepositories;
use crate::repositories::users::{connector_accounts, connector_credentials};
use crate::services::connector_oauth::Provider;
use crate::types::UserContext;

const PROVIDER_REPROVISIONED: &str = "provider_reprovisioned";

#[derive(Debug, Serialize)]
pub(crate) struct ReprovisionResponse {
    pub provider: String,
    pub accounts_reset: u64,
    pub credentials_deleted: u64,
    pub error_code: &'static str,
}

pub(crate) async fn reprovision_connector_handler(
    Extension(env): Extension<AdminEnv>,
    Extension(user_ctx): Extension<UserContext>,
    State(repos): State<Arc<AdminRepositories>>,
    Path(provider): Path<String>,
) -> AdminResult<Response> {
    if !user_ctx.is_admin {
        return Err(AdminError::Forbidden("Admin access required".to_owned()));
    }
    let provider = Provider::try_from(provider).map_err(AdminError::BadRequest)?;
    if !provider.configured(&env.services()) || !provider.requires_auth(&env.services()) {
        return Err(AdminError::NotFound(
            "No authenticated connector with this id".to_owned(),
        ));
    }

    let mut tx = repos.users.begin().await?;
    let accounts_reset =
        connector_accounts::reprovision_provider(&mut tx, provider.slug(), PROVIDER_REPROVISIONED)
            .await?;
    let credentials_deleted =
        connector_credentials::delete_all_for_provider(&mut tx, provider.slug()).await?;
    connector_accounts::delete_all_pending(&mut tx, provider.slug()).await?;
    tx.commit().await?;

    tracing::info!(
        actor = %user_ctx.user_id, provider = provider.slug(), accounts_reset,
        "Connector reprovisioned"
    );
    Ok(Json(ReprovisionResponse {
        provider: provider.slug().to_owned(),
        accounts_reset,
        credentials_deleted,
        error_code: PROVIDER_REPROVISIONED,
    })
    .into_response())
}
