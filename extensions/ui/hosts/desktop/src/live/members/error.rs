//! Why a call to a business member's route failed, cheap to clone so an
//! event can carry it.

use systemprompt_device::client::ClientError;

/// A failed call to the Pages, SEO, CRM or Messages routes.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MembersError {
    #[error("No instance is signed in")]
    NoInstance,
    #[error("This instance does not serve it")]
    NotServed,
    #[error("This account may not do that here")]
    Forbidden,
    #[error("The instance takes this step only from a browser session")]
    HumanRequired,
    #[error("The page changed since this draft began")]
    StaleBase,
    #[error("Join the conversation to do that")]
    NotAMember,
    #[error("The signed-in account is not known yet")]
    NoIdentity,
    #[error("{message}")]
    Answered {
        status: u16,
        key: String,
        message: String,
    },
    #[error("{0}")]
    Refused(String),
    #[error("The instance could not answer: {0}")]
    Unreachable(String),
    #[error("The instance answered in a form this app does not read: {0}")]
    Protocol(#[from] Unread),
}

/// What this app could not read of an instance's answer or of the path it
/// would call.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Unread {
    #[error("the path left the instance")]
    LeftInstance,
    #[error("a stream line is longer than this app reads")]
    LineTooLong,
    #[error("the path is not a path: {0}")]
    BadPath(#[from] url::ParseError),
    #[error("line {line}, column {column}: {class:?}")]
    Json {
        line: usize,
        column: usize,
        class: serde_json::error::Category,
    },
}

impl From<serde_json::Error> for Unread {
    fn from(error: serde_json::Error) -> Self {
        Self::Json {
            line: error.line(),
            column: error.column(),
            class: error.classify(),
        }
    }
}

impl From<ClientError> for MembersError {
    fn from(error: ClientError) -> Self {
        match error {
            ClientError::Unauthorized { .. } | ClientError::Forbidden { .. } => Self::Forbidden,
            other => Self::Unreachable(other.to_string()),
        }
    }
}

// Why: the members answer {error, code?} and the messaging member
// {error: <key>, message}; the code or key names the states this app draws
// on their own (a step only a browser takes, a stale base, a conversation
// only its members post to), and the message is the cause said otherwise.
#[must_use]
pub fn from_answer(status: u16, body: &[u8]) -> MembersError {
    #[derive(serde::Deserialize)]
    struct Body {
        #[serde(default)]
        error: Option<String>,
        #[serde(default)]
        code: Option<String>,
        #[serde(default)]
        message: Option<String>,
    }
    let parsed = match serde_json::from_slice::<Body>(body) {
        Ok(parsed) => Some(parsed),
        Err(error) => {
            tracing::debug!(%error, status, "the instance's refusal is not the members' shape");
            None
        },
    };
    let code = parsed
        .as_ref()
        .and_then(|b| b.code.as_deref().or(b.error.as_deref()));
    match (status, code) {
        (_, Some("human_required")) => MembersError::HumanRequired,
        (_, Some("stale_base")) => MembersError::StaleBase,
        (403, Some("not_a_member")) => MembersError::NotAMember,
        (403, _) => parsed
            .and_then(|b| b.message.or(b.error))
            .filter(|e| e.contains("person") || e.contains("human"))
            .map_or(MembersError::Forbidden, |_| MembersError::HumanRequired),
        (404 | 405, None) if parsed.is_none() => MembersError::NotServed,
        (_, Some(key)) => {
            let key = key.to_owned();
            let message = parsed
                .and_then(|b| b.message)
                .unwrap_or_else(|| key.clone());
            MembersError::Answered {
                status,
                key,
                message,
            }
        },
        _ => MembersError::Refused(
            parsed
                .and_then(|b| b.message.or(b.error))
                .unwrap_or_else(|| format!("the instance answered {status}")),
        ),
    }
}
