//! One-shot exchange codes for the bridge device-link flow.
//!
//! Only the hash is stored, and codes are short-lived: the code travels through
//! a browser redirect, so a leaked log line must not stay usable. The window is
//! ten minutes rather than the two a machine round-trip needs, because the
//! browserless path asks a person to read the code off a screen and type it
//! into a terminal.

use std::sync::Arc;

use chrono::{DateTime, Duration as ChronoDuration, Utc};
use rand::RngCore;
use sha2::{Digest, Sha256};
use systemprompt::identifiers::{ClientId, UserId};
use systemprompt::oauth::OauthError;
use systemprompt::oauth::repository::CreateExchangeCodeParams;
use systemprompt::oauth::services::{DeviceLinkUiRequest, issue_device_link_code};
use systemprompt::users::UserService;

use super::error::Result;
use crate::repositories::BridgeRepository;

const EXCHANGE_CODE_BYTES: usize = 32;
pub const EXCHANGE_CODE_TTL_SECONDS: i64 = 600;

#[derive(Debug)]
pub struct IssuedExchangeCode {
    pub code: String,
    pub expires_at: DateTime<Utc>,
}

impl BridgeRepository {
    pub async fn issue_exchange_code(&self, user_id: &UserId) -> Result<IssuedExchangeCode> {
        let code = generate_code();
        let code_hash = hash_code(&code);
        let expires_at = Utc::now() + ChronoDuration::seconds(EXCHANGE_CODE_TTL_SECONDS);

        self.core
            .oauth
            .create_bridge_exchange_code(CreateExchangeCodeParams {
                code_hash: &code_hash,
                user_id,
                expires_at,
            })
            .await?;

        Ok(IssuedExchangeCode { code, expires_at })
    }

    pub async fn is_person_ui_client(
        &self,
        client_id: &ClientId,
    ) -> std::result::Result<bool, OauthError> {
        self.core.oauth.is_person_ui_client(client_id).await
    }

    // Why: a link that asks for the person's UI session is issued by core,
    // which checks the person_ui request and stores it on the code.
    pub async fn issue_device_link_code(
        &self,
        user_id: &UserId,
        ui: DeviceLinkUiRequest<'_>,
    ) -> std::result::Result<IssuedExchangeCode, OauthError> {
        let users = UserService::new(Arc::new(self.core.users.clone()));
        let issued = issue_device_link_code(&self.core.oauth, &users, user_id, ui).await?;
        Ok(IssuedExchangeCode {
            code: issued.code,
            expires_at: issued.expires_at,
        })
    }
}

fn generate_code() -> String {
    let mut raw = [0u8; EXCHANGE_CODE_BYTES];
    rand::rng().fill_bytes(&mut raw);
    hex::encode(raw)
}

fn hash_code(code: &str) -> String {
    hex::encode(Sha256::digest(code.as_bytes()))
}
