//! The messaging error, and the HTTP status each variant answers with.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use systemprompt::extension::NotificationSinkError;
use systemprompt::identifiers::DocumentId;
use systemprompt::identifiers::error::IdValidationError;
use systemprompt::models::notifications::NotificationKindError;
use systemprompt::users::UserError;
use systemprompt_member_kit::MemberError;

#[derive(Debug, thiserror::Error)]
pub enum MessagingError {
    #[error("conversation not found")]
    ConversationNotFound,
    #[error("message not found")]
    MessageNotFound,
    #[error("member not found")]
    MemberNotFound,
    #[error("only the author may change this message")]
    NotAuthor,
    #[error("only a channel's creator may remove another member")]
    NotCreator,
    #[error("direct messages have a fixed pair of members")]
    NotAChannel,
    #[error("a channel with that name already exists")]
    ChannelExists,
    #[error("{0}")]
    Invalid(&'static str),
    #[error("no active user matches {0}")]
    UnknownMember(String),
    #[error("no agent named {0}")]
    UnknownAgent(String),
    #[error("join the conversation to do that")]
    NotAMember,
    #[error("an identifier in the request is malformed")]
    InvalidId(#[from] IdValidationError),
    #[error("the request carries no bearer token to share documents with")]
    NoBearer,
    #[error("sharing a document needs a recent sign-in")]
    StepUpRequired,
    #[error("document {document} could not be shared (status {status})")]
    GrantRefused { document: DocumentId, status: u16 },
    #[error("document sharing request failed")]
    GrantTransport(#[from] reqwest::Error),
    #[error("notification kind is invalid")]
    Kind(#[from] NotificationKindError),
    #[error("notification could not be recorded")]
    Notification(#[from] NotificationSinkError),
    #[error("messaging query failed")]
    Database(#[from] sqlx::Error),
    #[error("user lookup failed")]
    Users(#[from] UserError),
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    error: &'static str,
    message: String,
}

impl MessagingError {
    const fn status_and_key(&self) -> (StatusCode, &'static str) {
        match self {
            Self::ConversationNotFound => (StatusCode::NOT_FOUND, "conversation_not_found"),
            Self::MessageNotFound => (StatusCode::NOT_FOUND, "message_not_found"),
            Self::MemberNotFound => (StatusCode::NOT_FOUND, "member_not_found"),
            Self::NotAuthor => (StatusCode::FORBIDDEN, "not_author"),
            Self::NotCreator => (StatusCode::FORBIDDEN, "not_creator"),
            Self::NotAMember => (StatusCode::FORBIDDEN, "not_a_member"),
            Self::NotAChannel => (StatusCode::CONFLICT, "not_a_channel"),
            Self::ChannelExists => (StatusCode::CONFLICT, "channel_exists"),
            Self::Invalid(_)
            | Self::UnknownMember(_)
            | Self::UnknownAgent(_)
            | Self::InvalidId(_)
            | Self::Kind(_) => {
                (StatusCode::BAD_REQUEST, "invalid_params")
            },
            Self::NoBearer | Self::StepUpRequired => (StatusCode::UNAUTHORIZED, "step_up_required"),
            Self::GrantRefused { .. } => (StatusCode::FORBIDDEN, "document_share_refused"),
            Self::GrantTransport(_) => (StatusCode::BAD_GATEWAY, "document_share_failed"),
            Self::Notification(_) | Self::Database(_) | Self::Users(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "internal")
            },
        }
    }
}

impl IntoResponse for MessagingError {
    fn into_response(self) -> Response {
        let (status, error) = self.status_and_key();
        let message = if status.is_server_error() {
            tracing::error!(error = %self, source = ?std::error::Error::source(&self), "messaging request failed");
            "The request could not be completed.".to_owned()
        } else {
            self.to_string()
        };
        (status, Json(ErrorBody { error, message })).into_response()
    }
}

impl MemberError for MessagingError {
    const MEMBER: &'static str = "messages";

    fn http_status(&self) -> StatusCode {
        self.status_and_key().0
    }

    fn public_message(&self) -> String {
        "The request could not be completed.".to_owned()
    }
}

systemprompt_member_kit::member_error_into_mcp!(MessagingError);
