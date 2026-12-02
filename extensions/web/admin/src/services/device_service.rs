//! Device enrolment and personal access token lifecycle.

use chrono::{DateTime, Utc};
use systemprompt::identifiers::UserId;

use crate::error::{AdminError, AdminResult};
use crate::repositories::AdminRepositories;
use crate::repositories::bridge::{EnrollDeviceParams, EnrolledDevice, IssuedApiKey};

pub(crate) async fn enroll_device(
    repos: &AdminRepositories,
    user_id: &UserId,
    req: EnrollDeviceParams<'_>,
) -> AdminResult<EnrolledDevice> {
    Ok(repos.bridge.enroll_device(user_id, req).await?)
}

pub(crate) async fn issue_pat(
    repos: &AdminRepositories,
    user_id: &UserId,
    name: &str,
    expires_at: Option<DateTime<Utc>>,
) -> AdminResult<IssuedApiKey> {
    let issued = repos
        .bridge
        .issue_api_key(user_id, name, expires_at)
        .await?;
    Ok(issued)
}

pub(crate) async fn revoke_pat(
    repos: &AdminRepositories,
    user_id: &UserId,
    id: &str,
) -> AdminResult<()> {
    let revoked = repos.bridge.revoke_api_key(user_id, id).await?;
    if !revoked {
        return Err(AdminError::NotFound("PAT not found".to_owned()));
    }
    Ok(())
}

pub(crate) async fn revoke_device_cert(
    repos: &AdminRepositories,
    user_id: &UserId,
    id: &str,
) -> AdminResult<()> {
    let revoked = repos.bridge.revoke_device_cert(user_id, id).await?;
    if !revoked {
        return Err(AdminError::NotFound("cert not found".to_owned()));
    }
    Ok(())
}
