//! Error type shared by every job in this crate.

use systemprompt::content::ContentError;
use systemprompt::generator::PublishError;
use systemprompt::traits::{MissingDependency, ProviderError};
use systemprompt_web_shared::config::ExtensionConfigErrors;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum JobError {
    #[error("Job context missing required value: {0}")]
    MissingContext(#[from] MissingDependency),

    #[error("Blog configuration is invalid: {0}")]
    BlogConfig(#[from] ExtensionConfigErrors),

    #[error("Content error: {0}")]
    Content(#[from] ContentError),

    #[error("Content query failed: {0}")]
    Database(#[from] sqlx::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("YAML error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    #[error("Format error: {0}")]
    Format(#[from] std::fmt::Error),

    #[error("Publish error: {0}")]
    Publish(#[from] PublishError),
}

impl From<JobError> for ProviderError {
    fn from(err: JobError) -> Self {
        Self::Internal(Box::new(err))
    }
}
