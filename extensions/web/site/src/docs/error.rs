//! Error type for the documentation providers.

use systemprompt::identifiers::ContentId;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DocsError {
    #[error("Content not found: {0}")]
    ContentNotFound(ContentId),

    #[error("Content item required for docs page")]
    ContentItemRequired,

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Content serialisation failed: {0}")]
    Serialise(#[from] serde_json::Error),
}
