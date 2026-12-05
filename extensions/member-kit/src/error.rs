//! [`MemberError`]: a member error's HTTP status and wire code, and its mapping to a JSON response and an MCP error.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use rmcp::ErrorData as McpError;
use serde::Serialize;

pub trait MemberError: std::error::Error {
    const MEMBER: &'static str;

    fn http_status(&self) -> StatusCode;

    fn wire_code(&self) -> Option<&'static str> {
        None
    }

    fn detail(&self) -> String {
        self.to_string()
    }

    fn public_message(&self) -> String {
        self.to_string()
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    code: Option<&'static str>,
}

pub fn respond<E: MemberError>(error: &E) -> Response {
    let status = error.http_status();
    if status.is_server_error() {
        tracing::error!(error = %error.detail(), source = ?error.source(), "{} request failed", E::MEMBER);
    }
    let body = ErrorBody {
        error: error.to_string(),
        code: error.wire_code(),
    };
    (status, Json(body)).into_response()
}

pub fn into_mcp<E: MemberError>(error: &E) -> McpError {
    let data = error
        .wire_code()
        .map(|code| serde_json::json!({ "code": code }));
    if error.http_status().is_server_error() {
        tracing::error!(error = %error.detail(), source = ?error.source(), "{} tool failed", E::MEMBER);
        McpError::internal_error(error.public_message(), data)
    } else {
        McpError::invalid_params(error.to_string(), data)
    }
}

#[macro_export]
macro_rules! member_error_into_mcp {
    ($ty:ty) => {
        impl From<$ty> for $crate::__private::rmcp::ErrorData {
            fn from(error: $ty) -> Self {
                $crate::into_mcp(&error)
            }
        }
    };
}

#[macro_export]
macro_rules! member_error_into_response {
    ($ty:ty) => {
        impl $crate::__private::axum::response::IntoResponse for $ty {
            fn into_response(self) -> $crate::__private::axum::response::Response {
                $crate::respond(&self)
            }
        }
    };
}
