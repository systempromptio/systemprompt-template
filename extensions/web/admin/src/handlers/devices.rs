//! HTTP handlers for registered device management.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use systemprompt::identifiers::UserId;

use crate::error::{AdminError, AdminResult};
use crate::repositories::AdminRepositories;
use crate::repositories::bridge::EnrollDeviceParams;
use crate::services::device_service;
use crate::types::UserContext;

#[derive(Debug, Deserialize)]
pub(crate) struct IssueApiKeyRequest {
    pub name: String,
    #[serde(default)]
    pub expires_at: Option<DateTime<Utc>>,
}


pub(crate) async fn issue_pat(
    Extension(user_ctx): Extension<UserContext>,
    State(repos): State<Arc<AdminRepositories>>,
    Json(body): Json<IssueApiKeyRequest>,
) -> AdminResult<Response> {
    let issued =
        device_service::issue_pat(&repos, &user_ctx.user_id, &body.name, body.expires_at).await?;
    Ok(Json(issued).into_response())
}

pub(crate) async fn revoke_pat(
    Extension(user_ctx): Extension<UserContext>,
    State(repos): State<Arc<AdminRepositories>>,
    Path(id): Path<String>,
) -> AdminResult<Response> {
    device_service::revoke_pat(&repos, &user_ctx.user_id, &id).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

#[derive(Debug, Deserialize)]
pub(crate) struct EnrollDeviceRequest {
    pub user_id: UserId,
    pub name: String,
    pub platform: String,
    #[serde(default)]
    pub hostname: Option<String>,
    #[serde(default)]
    pub expires_at: Option<DateTime<Utc>>,
}


pub(crate) async fn enroll_device(
    Extension(user_ctx): Extension<UserContext>,
    State(repos): State<Arc<AdminRepositories>>,
    Json(body): Json<EnrollDeviceRequest>,
) -> AdminResult<Response> {
    // Why: `admin`, not `is_console`. Enrolling a device mints a certificate
    // for an arbitrary account.
    user_ctx.require_admin()?;
    let target = body.user_id;
    let hostname = body.hostname.unwrap_or_default();
    let enrolled = device_service::enroll_device(
        &repos,
        &target,
        EnrollDeviceParams {
            name: &body.name,
            platform: &body.platform,
            hostname: &hostname,
            expires_at: body.expires_at,
        },
    )
    .await?;
    Ok((StatusCode::CREATED, Json(enrolled)).into_response())
}

pub(crate) async fn revoke_cert(
    Extension(user_ctx): Extension<UserContext>,
    State(repos): State<Arc<AdminRepositories>>,
    Path(id): Path<String>,
) -> AdminResult<Response> {
    device_service::revoke_device_cert(&repos, &user_ctx.user_id, &id).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

// Why: the self-service revokers above match on `id AND user_id`, which is
// what makes a guessable token id safe to expose. The fleet page needs the
// opposite: an administrator disabling somebody else's credential, on a route
// the write tier already gates to the admin roles. It is a separate handler
// because that difference is the whole authorisation story, and burying it in
// a branch inside the self-service one would hide it.
pub(crate) async fn admin_revoke_credential(
    State(repos): State<Arc<AdminRepositories>>,
    Path((kind, id)): Path<(String, String)>,
) -> AdminResult<Response> {
    let revoked = match kind.as_str() {
        "pats" => repos.devices.revoke_any_api_key(&id).await,
        "certs" => repos.devices.revoke_any_device_cert(&id).await,
        _ => {
            return Err(AdminError::NotFound(format!(
                "unknown credential kind: {kind}"
            )));
        },
    }?;

    if revoked {
        Ok(StatusCode::NO_CONTENT.into_response())
    } else {
        Err(AdminError::NotFound(
            "no active credential with that id".to_owned(),
        ))
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct SetCertExpiryRequest {
    #[serde(default)]
    pub valid_until: Option<DateTime<Utc>>,
}

// Why: sets or clears the window on someone else's certificate, on the same
// admin-gated tier as the fleet revoke. The window is not the revocation:
// the sweep stamps `revoked_at` once it passes, which is what core reads.
pub(crate) async fn admin_set_cert_expiry(
    State(repos): State<Arc<AdminRepositories>>,
    Path(id): Path<String>,
    Json(body): Json<SetCertExpiryRequest>,
) -> AdminResult<Response> {
    if body.valid_until.is_some_and(|until| until <= Utc::now()) {
        return Err(AdminError::BadRequest(
            "valid_until must be in the future".to_owned(),
        ));
    }
    let set = repos
        .devices
        .set_device_cert_validity(&id, body.valid_until)
        .await?;
    if set {
        Ok(StatusCode::NO_CONTENT.into_response())
    } else {
        Err(AdminError::NotFound(
            "no active certificate with that id".to_owned(),
        ))
    }
}
