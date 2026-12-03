//! How a knowledge client call fails.

use crate::KnowledgeInputError;
use crate::exchange::KnowledgeRevisionConflict;
use systemprompt_identifiers::error::IdValidationError;

pub(crate) const SLUG_TAKEN: &str = "slug_taken";

pub type KnowledgeClientResult<T> = Result<T, KnowledgeClientError>;

/// A knowledge call that did not return its reply.
///
/// `Refused` is the instance's answer with its status, its stable
/// `error_key` (`knowledge_not_found`, `knowledge_forbidden`,
/// `invalid_input`, `too_large`, `search_unavailable`...) and its message;
/// a save refused because the variant moved on is `RevisionConflict`, and
/// a space or document whose slug is taken is `SlugTaken`.
#[derive(Debug, thiserror::Error)]
pub enum KnowledgeClientError {
    #[error("the instance could not be reached")]
    Transport(#[source] reqwest::Error),
    #[error("the instance URL is not valid")]
    Url(#[from] url::ParseError),
    #[error("the instance answered something the client cannot read")]
    Undecodable(#[source] serde_json::Error),
    #[error(transparent)]
    Input(#[from] KnowledgeInputError),
    #[error(transparent)]
    Id(#[from] IdValidationError),
    #[error("the variant is at revision {}, not {}", .0.current, .0.expected)]
    RevisionConflict(KnowledgeRevisionConflict),
    #[error("the slug is already taken: {message}")]
    SlugTaken { message: String },
    #[error("refused ({status}): {message}")]
    Refused {
        status: u16,
        key: Option<String>,
        message: String,
    },
}

impl KnowledgeClientError {
    #[must_use]
    pub fn key(&self) -> Option<&str> {
        match self {
            Self::Refused { key, .. } => key.as_deref(),
            Self::RevisionConflict(_) => Some("revision_conflict"),
            Self::SlugTaken { .. } => Some(SLUG_TAKEN),
            Self::Input(_) | Self::Id(_) => Some("invalid_input"),
            Self::Transport(_) | Self::Url(_) | Self::Undecodable(_) => None,
        }
    }

    #[must_use]
    pub fn refused(status: u16, key: &str, message: impl Into<String>) -> Self {
        Self::Refused {
            status,
            key: Some(key.to_owned()),
            message: message.into(),
        }
    }
}
