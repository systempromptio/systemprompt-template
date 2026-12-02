//! Error type shared by the bridge repositories.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum BridgeRepoError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("User store error: {0}")]
    Users(#[from] systemprompt::users::UserError),
    #[error("OAuth store error: {0}")]
    Oauth(#[from] systemprompt::oauth::OauthError),
    #[error("Validation error: {0}")]
    Validation(String),
}

pub type Result<T> = std::result::Result<T, BridgeRepoError>;
