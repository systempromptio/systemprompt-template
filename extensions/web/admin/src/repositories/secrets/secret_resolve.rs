//! Short-lived resolution tokens that let a plugin fetch its secrets once.

use std::collections::HashMap;

use sha2::{Digest, Sha256};

use systemprompt::identifiers::{PluginId, UserId};

use crate::repositories::secrets::secret_crypto;

use crate::repositories::secrets::secret_keys;

use crate::repositories::SecretsRepository;
use systemprompt_web_shared::error::MarketplaceError;

impl SecretsRepository {
    pub async fn create_resolution_token(
        &self,
        user_id: &UserId,
        plugin_id: &PluginId,
    ) -> Result<String, MarketplaceError> {
        let raw_token = uuid::Uuid::new_v4().to_string();
        let token_hash = hex::encode(Sha256::digest(raw_token.as_bytes()));
        let id = uuid::Uuid::new_v4().to_string();

        sqlx::query!(
            "INSERT INTO secret_resolution_tokens (id, user_id, plugin_id, token_hash, expires_at) \
         VALUES ($1, $2, $3, $4, NOW() + INTERVAL '5 minutes')",
            id,
            user_id.as_str(),
            plugin_id.as_str(),
            token_hash,
        )
        .execute(&self.pool)
        .await?;

        tracing::debug!(user_id = %user_id, plugin_id = %plugin_id, "Created resolution token");
        Ok(raw_token)
    }

    pub async fn validate_and_consume_token(
        &self,
        raw_token: &str,
    ) -> Result<(UserId, PluginId), MarketplaceError> {
        let token_hash = hex::encode(Sha256::digest(raw_token.as_bytes()));

        let row = sqlx::query!(
            r#"UPDATE secret_resolution_tokens SET used_at = NOW()
         WHERE token_hash = $1 AND expires_at > NOW() AND used_at IS NULL
         RETURNING user_id AS "user_id: UserId", plugin_id AS "plugin_id: PluginId""#,
            token_hash,
        )
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(r) => {
                tracing::debug!(user_id = %r.user_id, plugin_id = %r.plugin_id, "Consumed resolution token");
                Ok((r.user_id, r.plugin_id))
            },
            None => Err(MarketplaceError::Internal(
                "Invalid or expired token".to_owned(),
            )),
        }
    }

    pub async fn resolve_secrets_for_plugin(
        &self,
        user_id: &UserId,
        plugin_id: &PluginId,
        cipher: &dyn systemprompt::traits::MemberCipher,
    ) -> Result<HashMap<String, String>, MarketplaceError> {
        let dek = secret_keys::get_or_create_user_dek(&self.pool, user_id, cipher)
            .await
            .map_err(|e| MarketplaceError::Crypto(e.to_string()))?;

        let rows = sqlx::query!(
            "SELECT var_name, encrypted_value, value_nonce, key_version \
         FROM plugin_env_vars \
         WHERE user_id = $1 AND plugin_id = $2 AND is_secret = true \
         AND encrypted_value IS NOT NULL AND key_version > 0",
            user_id.as_str(),
            plugin_id.as_str(),
        )
        .fetch_all(&self.pool)
        .await?;

        let mut secrets = HashMap::new();
        for row in &rows {
            let encrypted_value = row.encrypted_value.as_deref().unwrap_or(&[]);
            let value_nonce = row.value_nonce.as_deref().unwrap_or(&[]);
            let nonce: [u8; 12] = value_nonce
                .try_into()
                // Why: lint-ok: error-adapt — TryFromSliceError is variant-less
                .map_err(|e: std::array::TryFromSliceError| {
                    MarketplaceError::Internal(format!(
                        "Invalid nonce length for var {}: {e}",
                        row.var_name
                    ))
                })?;
            let plaintext = secret_crypto::decrypt(&dek, &nonce, encrypted_value)
                .map_err(|e| MarketplaceError::Crypto(e.to_string()))?;
            // Why: lint-ok: error-adapt — FromUtf8Error is variant-less
            let value = String::from_utf8(plaintext).map_err(|e| {
                MarketplaceError::Internal(format!("Decrypted value is not valid UTF-8: {e}"))
            })?;
            secrets.insert(row.var_name.clone(), value);
        }

        let audit_id = uuid::Uuid::new_v4().to_string();
        sqlx::query!(
            "INSERT INTO secret_audit_log (id, user_id, plugin_id, var_name, action, actor_id) \
         VALUES ($1, $2, $3, '*', 'accessed', $2)",
            audit_id,
            user_id.as_str(),
            plugin_id.as_str(),
        )
        .execute(&self.pool)
        .await?;

        tracing::info!(
            user_id = %user_id,
            plugin_id = %plugin_id,
            count = secrets.len(),
            "Resolved secrets for plugin"
        );
        Ok(secrets)
    }
}
