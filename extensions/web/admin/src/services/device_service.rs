//! Device enrolment and personal access token lifecycle.

use chrono::{DateTime, Utc};
use systemprompt::identifiers::UserId;

use crate::error::{AdminError, AdminResult};
use crate::repositories::AdminRepositories;
use crate::repositories::bridge::{EnrollDeviceParams, EnrolledDevice, IssuedApiKey};

pub(crate) struct EnrollDeviceInput<'a> {
    pub name: &'a str,
    pub platform: &'a str,
    pub hostname: &'a str,
    pub expires_at: Option<DateTime<Utc>>,
}

pub(crate) async fn enroll_device(
    repos: &AdminRepositories,
    user_id: &UserId,
    req: EnrollDeviceInput<'_>,
) -> AdminResult<EnrolledDevice> {
    let enrolled = repos
        .bridge
        .enroll_device(
            user_id,
            EnrollDeviceParams {
                name: req.name,
                platform: req.platform,
                hostname: req.hostname,
                expires_at: req.expires_at,
            },
        )
        .await?;
    Ok(enrolled)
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
