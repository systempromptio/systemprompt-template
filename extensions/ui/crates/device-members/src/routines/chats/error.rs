//! Every way a cloud chats call fails.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt::device::client::ClientError;

use super::wire::{ChatFault, ChatThread};

/// Why a cloud chats call did not succeed.
#[derive(Debug, thiserror::Error)]
pub enum ChatsError {
    #[error("the thread changed meanwhile")]
    Conflict { current: Option<Box<ChatThread>> },
    #[error("another account holds this thread id")]
    IdTaken,
    #[error("the thread is not there")]
    NotFound,
    #[error("a change to an existing thread needs its revision")]
    PreconditionRequired,
    #[error("a reply is already running in this thread")]
    Busy,
    #[error("too many replies are running for this account")]
    TooManyReplies,
    #[error("the instance's rules do not allow this model")]
    ModelNotAllowed,
    #[error("the instance has no model service")]
    AiUnavailable,
    #[error("the instance refused the request ({status} {key})")]
    Refused { status: u16, key: String },
    #[error("the instance answered in a shape this client does not read: {what}")]
    Protocol { what: &'static str },
    #[error("the instance could not be asked")]
    Instance(#[source] ClientError),
}

impl From<ClientError> for ChatsError {
    fn from(error: ClientError) -> Self {
        Self::Instance(error)
    }
}

impl ChatsError {
    pub fn from_refusal(status: u16, body: &[u8]) -> Self {
        // Why: discard-ok: a body that is no chat fault classifies by status.
        let fault = serde_json::from_slice::<ChatFault>(body).ok();
        let key = fault
            .as_ref()
            .map_or_else(String::new, |fault| fault.error.key.clone());
        match key.as_str() {
            "revision_conflict" => Self::Conflict {
                current: fault.and_then(|fault| fault.current).map(Box::new),
            },
            "id_taken" => Self::IdTaken,
            "not_found" => Self::NotFound,
            "precondition_required" => Self::PreconditionRequired,
            "busy" => Self::Busy,
            "too_many_replies" => Self::TooManyReplies,
            "model_not_allowed" => Self::ModelNotAllowed,
            "ai_unavailable" => Self::AiUnavailable,
            _ => Self::Refused { status, key },
        }
    }
}
