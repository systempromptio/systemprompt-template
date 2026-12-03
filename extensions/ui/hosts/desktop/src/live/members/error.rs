//! Why a call to the messaging member's routes failed, cheap to clone so an
//! event can carry it.

use systemprompt_device::client::ClientError;

/// A failed call to the Messages routes.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MembersError {
    #[error("No instance is signed in")]
    NoInstance,
    #[error("This instance does not serve it")]
    NotServed,
    #[error("This account may not do that here")]
    Forbidden,
    #[error("{0}")]
    Refused(String),
    #[error("The instance could not answer: {0}")]
    Unreachable(String),
    #[error("The instance answered in a form this app does not read: {0}")]
    Protocol(String),
}

impl From<ClientError> for MembersError {
    fn from(error: ClientError) -> Self {
        match error {
            ClientError::Unauthorized { .. } | ClientError::Forbidden { .. } => Self::Forbidden,
            other => Self::Unreachable(other.to_string()),
        }
    }
}

// Why: the members answer {error, code?}; a route the instance does not
// serve answers 404 or 405 with no body of ours.
#[must_use]
pub fn from_answer(status: u16, body: &[u8]) -> MembersError {
    #[derive(serde::Deserialize)]
    struct Body {
        #[serde(default)]
        error: Option<String>,
    }
    let parsed = serde_json::from_slice::<Body>(body).ok();
    match status {
        403 => MembersError::Forbidden,
        404 | 405 if parsed.is_none() => MembersError::NotServed,
        _ => MembersError::Refused(
            parsed
                .and_then(|b| b.error)
                .unwrap_or_else(|| format!("the instance answered {status}")),
        ),
    }
}
