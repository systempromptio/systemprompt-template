//! Bridge API key issue, hashing, and verification.

use chrono::{DateTime, Utc};
use rand::RngCore;
use sha2::{Digest, Sha256};
use systemprompt::identifiers::{ApiKeyId, UserId};
use systemprompt::users::{ApiKeyKind, ApiKeyLimits, CreateApiKeyParams, UserApiKey, UserStatus};
use uuid::Uuid;

use super::error::{BridgeRepoError, Result};
use crate::repositories::BridgeRepository;

pub const API_KEY_PREFIX: &str = "sp-live-";
const SECRET_BYTES: usize = 32;
const PREFIX_ID_BYTES: usize = 6;

#[derive(Debug, serde::Serialize)]
pub struct IssuedApiKey {
    pub id: String,
    pub name: String,
    pub key_prefix: String,
    pub secret: String,
    pub created_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
}

impl BridgeRepository {
    pub async fn issue_api_key(
        &self,
        user_id: &UserId,
        name: &str,
        expires_at: Option<DateTime<Utc>>,
    ) -> Result<IssuedApiKey> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(BridgeRepoError::Validation(
                "PAT name must not be empty".into(),
            ));
        }
        let (secret, record) = self.create_key(user_id, trimmed, expires_at).await?;
        Ok(IssuedApiKey {
            id: record.id.to_string(),
            name: record.name,
            key_prefix: record.key_prefix,
            secret,
            created_at: record.created_at,
            expires_at: record.expires_at,
        })
    }

    async fn create_key(
        &self,
        user_id: &UserId,
        name: &str,
        expires_at: Option<DateTime<Utc>>,
    ) -> Result<(String, UserApiKey)> {
        let id = ApiKeyId::new(format!("ak_{}", Uuid::new_v4().simple()));
        let (secret, key_prefix, key_hash) = generate_secret();
        let record = self
            .core
            .users
            .create_api_key(CreateApiKeyParams {
                id: &id,
                user_id,
                name,
                key_prefix: &key_prefix,
                key_hash: &key_hash,
                expires_at,
                limits: &ApiKeyLimits::default(),
                scopes: &[],
                purpose: None,
                kind: ApiKeyKind::User,
                issued_by: None,
            })
            .await?;
        Ok((secret, record))
    }

    pub async fn enroll_device(
        &self,
        user_id: &UserId,
        params: EnrollDeviceParams<'_>,
    ) -> Result<EnrolledDevice> {
        let EnrollDeviceParams {
            name,
            platform,
            hostname,
            expires_at,
        } = params;
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(BridgeRepoError::Validation(
                "Device name must not be empty".into(),
            ));
        }
        let platform_norm = platform.trim().to_lowercase();
        if !matches!(platform_norm.as_str(), "macos" | "windows" | "linux") {
            return Err(BridgeRepoError::Validation(
                "Platform must be one of macos, windows, linux".into(),
            ));
        }
        let hostname_norm = hostname.trim().to_owned();

        let (secret, key) = self.create_key(user_id, trimmed, expires_at).await?;
        let id = key.id.to_string();

        let link_row = sqlx::query!(
            r#"
        INSERT INTO device_app_links (device_id, user_id, app_platform, app_version, hostname)
        VALUES ($1, $2, $3, '', $4)
        RETURNING enrolled_at
        "#,
            id,
            user_id.as_str(),
            platform_norm,
            hostname_norm,
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(EnrolledDevice {
            id,
            user_id: user_id.clone(),
            name: key.name,
            key_prefix: key.key_prefix,
            secret,
            platform: platform_norm,
            hostname: hostname_norm,
            created_at: key.created_at,
            enrolled_at: link_row.enrolled_at,
            expires_at: key.expires_at,
        })
    }


    pub async fn revoke_api_key(&self, user_id: &UserId, id: &str) -> Result<bool> {
        Ok(self
            .core
            .users
            .revoke_api_key(&ApiKeyId::new(id), user_id)
            .await?)
    }

    // Why: the same acceptance rule as core's `ApiKeyService::verify` — an
    // unrevoked, unexpired key whose stored hash matches — plus an active owner,
    // so a PAT reads identically on the gateway and here. `last_used_at` is not
    // touched: the gateway's own use keeps it current.
    pub async fn find_api_key_user(&self, presented: &str) -> Result<Option<ApiKeyUser>> {
        let Some(key_prefix) = presented
            .strip_prefix(API_KEY_PREFIX)
            .and_then(|_| presented.split_once('.'))
            .map(|(prefix, _)| prefix)
        else {
            return Ok(None);
        };
        let Some(key) = self
            .core
            .users
            .find_active_api_key_by_prefix(key_prefix)
            .await?
            .filter(|k| k.is_active(Utc::now()) && k.key_hash == hash_secret(presented))
        else {
            return Ok(None);
        };
        let user = self
            .core
            .users
            .find_by_id(&key.user_id)
            .await?
            .filter(|u| u.status == UserStatus::Active);
        Ok(user.map(|u| ApiKeyUser {
            key_id: key.id.to_string(),
            user_id: u.id,
            username: u.name,
            email: u.email,
        }))
    }
}

#[derive(Debug, serde::Serialize)]
pub struct EnrolledDevice {
    pub id: String,
    pub user_id: UserId,
    pub name: String,
    pub key_prefix: String,
    pub secret: String,
    pub platform: String,
    pub hostname: String,
    pub created_at: Option<DateTime<Utc>>,
    pub enrolled_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug)]
pub struct EnrollDeviceParams<'a> {
    pub name: &'a str,
    pub platform: &'a str,
    pub hostname: &'a str,
    pub expires_at: Option<DateTime<Utc>>,
}


fn generate_secret() -> (String, String, String) {
    let mut raw = [0u8; SECRET_BYTES];
    rand::rng().fill_bytes(&mut raw);
    let encoded = hex::encode(raw);
    let key_prefix = format!("{API_KEY_PREFIX}{}", &encoded[..PREFIX_ID_BYTES * 2]);
    let secret = format!("{key_prefix}.{}", &encoded[PREFIX_ID_BYTES * 2..]);
    let key_hash = hash_secret(&secret);
    (secret, key_prefix, key_hash)
}

/// The user a presented PAT belongs to, for the surfaces that accept one in
/// place of a browser session.
#[derive(Debug, Clone)]
pub struct ApiKeyUser {
    pub key_id: String,
    pub user_id: UserId,
    pub username: String,
    pub email: String,
}


fn hash_secret(secret: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(secret.as_bytes());
    hex::encode(hasher.finalize())
}
