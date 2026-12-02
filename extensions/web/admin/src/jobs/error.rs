//! Error type shared by every admin-plane job.

use crate::error::AdminError;
use crate::repositories::secrets::secret_crypto::SecretCryptoError;
use systemprompt::traits::ProviderError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum JobError {
    #[error(transparent)]
    Identifier(#[from] systemprompt::identifiers::error::IdValidationError),
    #[error(transparent)]
    #[cfg(feature = "agents")]
    Ai(#[from] systemprompt::ai::error::AiError),
    #[error(transparent)]
    Provider(#[from] ProviderError),
    #[error("Job context missing required value: {0}")]
    MissingContext(#[from] systemprompt::traits::MissingDependency),

    #[error("Secret crypto error: {0}")]
    SecretCrypto(#[from] SecretCryptoError),

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("YAML error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Admin error: {0}")]
    Admin(#[from] AdminError),

    #[error("AI inference failed: {0}")]
    Inference(#[from] systemprompt::models::errors::AiInferenceError),

    #[error("{0}")]
    Other(String),

    #[error("job step failed")]
    Internal(#[source] Box<dyn std::error::Error + Send + Sync>),
}

impl From<JobError> for ProviderError {
    fn from(err: JobError) -> Self {
        Self::Internal(Box::new(err))
    }
}

impl JobError {
    pub fn other(msg: impl Into<String>) -> Self {
        Self::Other(msg.into())
    }

    pub fn internal<E: Into<Box<dyn std::error::Error + Send + Sync>>>(error: E) -> Self {
        Self::Internal(error.into())
    }
}
