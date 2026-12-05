//! The person's UI session a device link may carry.
//!
//! A desktop app that names its `person_ui` client adds five `ui_*`
//! parameters to the device-link page. The page carries them through the
//! approve form unchanged, and approving with them issues the code through
//! core's `issue_device_link_code`, so the device's session-pat answer also
//! returns a `ui_code`. Core checks the client, its redirect, the scope and
//! the S256 challenge; this module passes them through and turns core's
//! refusal into the page's 400. An instance that declares no such client
//! issues today's plain code, so a desktop that asks still signs in.

use axum::http::HeaderMap;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use systemprompt::identifiers::{ClientId, UserId};
use systemprompt::models::auth::JwtAudience;
use systemprompt::oauth::services::DeviceLinkUiRequest;
use systemprompt::oauth::{OauthError, OauthErrorKind};

use crate::env::AdminEnv;
use crate::error::{AdminError, AdminResult};
use crate::handlers::users::extract_token_from_headers;
use crate::repositories::AdminRepositories;
use crate::repositories::bridge::IssuedExchangeCode;

const REQUEST: &str = "device-link UI session request";

// Why: the field names are the query and form names, and mirror core's
// DEVICE_LINK_UI_* constants (systemprompt_models::bridge::gateway), which
// the core the root workspace pins does not export yet.
#[derive(Debug, Default, Clone, Deserialize, Serialize)]
#[expect(
    clippy::struct_field_names,
    reason = "the fields are the query and form names, prefix included"
)]
pub(crate) struct DeviceLinkUiParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ui_client_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ui_redirect_uri: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ui_scope: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ui_code_challenge: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ui_code_challenge_method: Option<String>,
}

impl DeviceLinkUiParams {
    pub(super) const fn is_requested(&self) -> bool {
        self.ui_client_id.is_some()
    }

    fn client_id(&self) -> AdminResult<ClientId> {
        ClientId::try_new(self.ui_client_id.clone().unwrap_or_default())
            .map_err(|invalid| AdminError::invalid(REQUEST, invalid))
    }
}

// Why: the parameters the page carries on: none when the client asked for no
// UI session or this instance declares no person_ui client by that id.
pub(super) async fn carried(
    repos: &AdminRepositories,
    ui: DeviceLinkUiParams,
) -> AdminResult<Option<DeviceLinkUiParams>> {
    if !ui.is_requested() || !declared(repos, &ui.client_id()?).await? {
        return Ok(None);
    }
    Ok(Some(ui))
}

async fn declared(repos: &AdminRepositories, client_id: &ClientId) -> AdminResult<bool> {
    repos
        .bridge
        .is_person_ui_client(client_id)
        .await
        .map_err(AdminError::internal)
}

pub(super) async fn issue_code(
    env: &AdminEnv,
    headers: &HeaderMap,
    repos: &AdminRepositories,
    user_id: &UserId,
    ui: &DeviceLinkUiParams,
) -> AdminResult<IssuedExchangeCode> {
    let client_id = ui.client_id()?;
    if !declared(repos, &client_id).await? {
        tracing::info!(client_id = %client_id, "device link asked for a UI session this instance does not declare; issuing the plain code");
        return Ok(repos.bridge.issue_exchange_code(user_id).await?);
    }
    let authenticated_at = browser_signed_in_at(env, headers).await?;
    let request = DeviceLinkUiRequest {
        client_id: &client_id,
        redirect_uri: ui.ui_redirect_uri.as_deref().unwrap_or_default(),
        scope: ui.ui_scope.as_deref().unwrap_or_default(),
        code_challenge: ui.ui_code_challenge.as_deref().unwrap_or_default(),
        code_challenge_method: ui.ui_code_challenge_method.as_deref().unwrap_or_default(),
        authenticated_at,
    };
    repos
        .bridge
        .issue_device_link_code(user_id, request)
        .await
        .map_err(refusal)
}

// Why: core needs when the person signed in to this browser, which only the
// browser session token states (its auth_time claim); a PAT is no sign-in.
async fn browser_signed_in_at(env: &AdminEnv, headers: &HeaderMap) -> AdminResult<DateTime<Utc>> {
    let token = extract_token_from_headers(headers)?;
    let (context, _user) =
        crate::services::auth::verify_bearer(env, &token, &[JwtAudience::Api]).await?;
    (context.auth_time > 0)
        .then(|| DateTime::from_timestamp(context.auth_time, 0))
        .flatten()
        .ok_or_else(|| AdminError::Unauthorized("The browser session states no sign-in".to_owned()))
}

fn refusal(error: OauthError) -> AdminError {
    match error.kind() {
        OauthErrorKind::InvalidRequest
        | OauthErrorKind::InvalidClient
        | OauthErrorKind::AccessDenied => AdminError::invalid(REQUEST, error),
        _ => AdminError::internal(error),
    }
}
