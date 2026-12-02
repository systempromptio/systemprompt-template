//! The admin plane's HTTP error type.
//!
//! Domain errors convert in via `From`, and the variant alone decides the API
//! error envelope it answers with, so handlers propagate with a bare `?`. The
//! response is core's `ApiError`, built by `capability_response`: a 5xx body
//! is the fixed public message of its code and the cause is logged once, never
//! serialised.

mod html;
#[cfg(feature = "mcp")]
mod managed;
#[cfg(feature = "mcp")]
mod orchestration;

pub use html::{AdminHtmlError, AdminHtmlResult};

use axum::response::{IntoResponse, Response};
use systemprompt::extension::router::{ApiHttpError, IntoApiError, capability_response};
use systemprompt::identifiers::error::IdValidationError;
use systemprompt::models::api::{ApiError, ErrorCode};
use systemprompt::traits::{BoxedSource, RepositoryError};
use thiserror::Error;

use crate::repositories::bridge::BridgeRepoError;
use crate::repositories::secrets::secret_crypto::SecretCryptoError;
use crate::templates::AdminTemplateError;

#[derive(Debug, Error)]
pub enum AdminError {
    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Unprocessable request: {0}")]
    Unprocessable(String),

    #[error("unprocessable {context}")]
    UnprocessableInput {
        context: &'static str,
        #[source]
        source: BoxedSource,
    },

    #[error("Bad request: {0}")]
    BadRequest(String),

    #[error("archive unreadable")]
    Archive(#[from] zip::result::ZipError),

    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("authentication failed")]
    Unauthenticated(#[source] BoxedSource),

    #[error("Forbidden: {0}")]
    Forbidden(String),

    #[error("refused")]
    Refused(#[source] BoxedSource),

    #[error("Conflict: {0}")]
    Conflict(String),

    #[error("Too many requests: {0}")]
    RateLimited(String),

    #[error("Unavailable: {0}")]
    Unavailable(String),

    #[error("Unavailable: {context}")]
    Upstream {
        context: &'static str,
        #[source]
        source: BoxedSource,
    },

    #[error("invalid {context}")]
    Invalid {
        context: &'static str,
        #[source]
        source: BoxedSource,
    },

    #[error("database error")]
    Database(#[from] sqlx::Error),

    #[error("access token repository error")]
    BridgeRepo(#[source] BridgeRepoError),

    #[error("IO error")]
    Io(#[from] std::io::Error),

    #[error("YAML error")]
    Yaml(#[from] serde_yaml::Error),

    #[error("JSON error")]
    Json(#[from] serde_json::Error),

    #[error(transparent)]
    MissingDependency(#[from] systemprompt::traits::MissingDependency),

    #[error("{path}")]
    ConfigFile {
        path: String,
        #[source]
        source: BoxedSource,
    },

    #[error("secret crypto error")]
    Crypto(#[from] SecretCryptoError),

    #[error("internal error")]
    Internal(#[source] BoxedSource),

    #[error("request refused by the API error model")]
    Http(ApiHttpError),
}

impl AdminError {
    #[must_use]
    pub fn internal<E: Into<BoxedSource>>(err: E) -> Self {
        Self::Internal(err.into())
    }

    #[must_use]
    pub fn invalid<E: Into<BoxedSource>>(context: &'static str, source: E) -> Self {
        Self::Invalid {
            context,
            source: source.into(),
        }
    }

    #[must_use]
    pub fn unprocessable<E: Into<BoxedSource>>(context: &'static str, source: E) -> Self {
        Self::UnprocessableInput {
            context,
            source: source.into(),
        }
    }

    #[must_use]
    pub fn upstream<E: Into<BoxedSource>>(context: &'static str, source: E) -> Self {
        Self::Upstream {
            context,
            source: source.into(),
        }
    }

    #[must_use]
    pub fn config_file(path: impl Into<String>, source: impl Into<BoxedSource>) -> Self {
        Self::ConfigFile {
            path: path.into(),
            source: source.into(),
        }
    }

    #[must_use]
    pub fn unauthenticated<E: Into<BoxedSource>>(err: E) -> Self {
        Self::Unauthenticated(err.into())
    }
}

impl From<AdminTemplateError> for AdminError {
    fn from(value: AdminTemplateError) -> Self {
        Self::Internal(Box::new(value))
    }
}

impl From<BridgeRepoError> for AdminError {
    fn from(value: BridgeRepoError) -> Self {
        Self::BridgeRepo(value)
    }
}

impl From<ApiError> for AdminError {
    fn from(value: ApiError) -> Self {
        Self::Http(ApiHttpError::from(value))
    }
}

impl From<RepositoryError> for AdminError {
    fn from(value: RepositoryError) -> Self {
        Self::from(ApiError::from(value))
    }
}

impl From<IdValidationError> for AdminError {
    fn from(value: IdValidationError) -> Self {
        Self::from(ApiError::from(value))
    }
}

impl From<systemprompt::oauth::OauthError> for AdminError {
    fn from(value: systemprompt::oauth::OauthError) -> Self {
        Self::Unauthenticated(Box::new(value))
    }
}

impl From<systemprompt::governance::authz::AuthzError> for AdminError {
    fn from(value: systemprompt::governance::authz::AuthzError) -> Self {
        match value {
            systemprompt::governance::authz::AuthzError::Validation(msg) => Self::BadRequest(msg),
            other => Self::Internal(Box::new(other)),
        }
    }
}

impl From<systemprompt::governance::authz::RuleTypeError> for AdminError {
    fn from(value: systemprompt::governance::authz::RuleTypeError) -> Self {
        Self::invalid("rule type", value)
    }
}

impl IntoApiError for AdminError {
    fn into_api_error(self) -> ApiError {
        match self {
            Self::NotFound(msg) => ApiError::not_found(msg),
            Self::BadRequest(msg) | Self::BridgeRepo(BridgeRepoError::Validation(msg)) => {
                ApiError::bad_request(msg)
            },
            Self::Invalid { context, source } => {
                ApiError::bad_request(format!("{context}: {source}")).with_source(source)
            },
            Self::Unprocessable(msg) => ApiError::validation_error(msg, Vec::new()),
            Self::UnprocessableInput { context, source } => {
                ApiError::validation_error(format!("{context}: {source}"), Vec::new())
                    .with_source(source)
            },
            Self::Archive(source) => {
                ApiError::validation_error(format!("archive unreadable: {source}"), Vec::new())
                    .with_source(source)
            },
            Self::Unauthorized(msg) => ApiError::unauthorized(msg),
            Self::Unauthenticated(source) => {
                ApiError::unauthorized("Unauthorized").with_source(source)
            },
            Self::Forbidden(msg) => ApiError::forbidden(msg),
            Self::Refused(source) => ApiError::forbidden(source.to_string()).with_source(source),
            Self::Conflict(msg) => ApiError::conflict(msg),
            Self::RateLimited(msg) => ApiError::rate_limited(msg),
            Self::Unavailable(msg) => ApiError::new(ErrorCode::ServiceUnavailable, msg),
            Self::Upstream { context, source } => {
                ApiError::new(ErrorCode::ServiceUnavailable, context).with_source(source)
            },
            Self::Database(source) => ApiError::internal("Admin database query failed", source),
            Self::BridgeRepo(source) => ApiError::internal("Access token store failed", source),
            Self::Io(source) => ApiError::internal("Admin file operation failed", source),
            Self::Yaml(source) => ApiError::internal("Admin YAML handling failed", source),
            Self::Json(source) => ApiError::internal("Admin JSON handling failed", source),
            Self::MissingDependency(source) => {
                ApiError::internal("Admin dependency missing", source)
            },
            config @ Self::ConfigFile { .. } => {
                ApiError::internal("Admin config file failed", Box::new(config))
            },
            Self::Crypto(source) => ApiError::internal("Secret crypto failed", source),
            Self::Internal(source) => ApiError::internal("Admin operation failed", source),
            Self::Http(error) => error.into_api_error(),
        }
    }
}

impl IntoResponse for AdminError {
    fn into_response(self) -> Response {
        capability_response(self)
    }
}

pub type AdminResult<T> = Result<T, AdminError>;
