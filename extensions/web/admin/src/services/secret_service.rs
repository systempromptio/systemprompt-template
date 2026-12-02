//! Secret resolution, auditing, and key rotation for the admin handlers.

use std::collections::HashMap;

use systemprompt::identifiers::{PluginId, UserId};

use crate::error::{AdminError, AdminResult};
use crate::repositories::AdminRepositories;
use crate::repositories::secrets::secret_audit::AuditLogRow;

pub(crate) async fn create_resolution_token(
    repos: &AdminRepositories,
    user_id: &UserId,
    plugin_id: &PluginId,
) -> AdminResult<String> {
    let token = repos
        .secrets
        .create_resolution_token(user_id, plugin_id)
        .await?;
    Ok(token)
}

pub(crate) async fn resolve_secrets(
    repos: &AdminRepositories,
    cipher: &dyn systemprompt::traits::MemberCipher,
    plugin_id: &PluginId,
    raw_token: &str,
) -> AdminResult<HashMap<String, String>> {
    let (user_id, token_plugin_id) = repos
        .secrets
        .validate_and_consume_token(raw_token)
        .await
        .map_err(|e| {
            tracing::warn!(error = %e, "Token validation failed");
            AdminError::Unauthorized("Invalid or expired token".to_owned())
        })?;

    if &token_plugin_id != plugin_id {
        return Err(AdminError::Forbidden("Token plugin mismatch".to_owned()));
    }

    let secrets = repos
        .secrets
        .resolve_secrets_for_plugin(&user_id, plugin_id, cipher)
        .await?;
    Ok(secrets)
}

pub(crate) async fn list_audit_log(
    repos: &AdminRepositories,
    user_id: &UserId,
    plugin_id: &PluginId,
) -> AdminResult<Vec<AuditLogRow>> {
    let rows = repos.secrets.list_audit_log(user_id, plugin_id).await?;
    Ok(rows)
}

pub(crate) async fn rotate_user_keys(
    repos: &AdminRepositories,
    cipher: &dyn systemprompt::traits::MemberCipher,
    user_id: &UserId,
    plugin_id: &PluginId,
) -> AdminResult<()> {
    repos.secrets.rotate_user_dek(user_id, cipher).await?;

    if let Err(e) = repos
        .secrets
        .insert_audit_entry(user_id, plugin_id, "rotated")
        .await
    {
        tracing::warn!(error = %e, "Failed to insert secret audit log");
    }
    Ok(())
}
