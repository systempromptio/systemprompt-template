//! Device certificate records issued to bridge installations.

use chrono::{DateTime, Utc};
use systemprompt::identifiers::{DeviceCertId, UserId};

use super::error::Result;
use crate::repositories::BridgeRepository;

#[derive(Debug, sqlx::FromRow)]
pub struct DeviceCertRow {
    pub id: String,
    pub fingerprint: String,
    pub label: String,
    pub enrolled_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
}

impl BridgeRepository {
    pub async fn revoke_device_cert(&self, user_id: &UserId, id: &str) -> Result<bool> {
        Ok(self
            .core
            .users
            .revoke_device_cert(&DeviceCertId::new(id), user_id)
            .await?)
    }
}
