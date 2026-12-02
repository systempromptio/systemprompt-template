//! The HTML face of [`AdminError`], for the server-rendered admin pages.

use axum::response::{Html, IntoResponse, Response};
use systemprompt::extension::router::IntoApiError;
use systemprompt_web_shared::html_escape;
use thiserror::Error;

use super::AdminError;

/// The HTML face of [`AdminError`]: the same `ApiError` classification as
/// the JSON face, rendered as a page, so a 5xx shows the fixed public message
/// and its cause is logged.
#[derive(Debug, Error)]
#[error(transparent)]
pub struct AdminHtmlError(pub AdminError);

impl IntoResponse for AdminHtmlError {
    fn into_response(self) -> Response {
        let error = self.0.into_api_error();
        let status = error.code.status_code();
        let cause = error.source().map(ToString::to_string);
        let message = if error.code.is_server_error() {
            tracing::error!(error_code = ?error.code, context = %error.message, cause = ?cause, "Admin page server error");
            error.code.public_server_message().to_owned()
        } else {
            tracing::warn!(error_code = ?error.code, message = %error.message, cause = ?cause, "Admin page client error");
            error.message
        };
        let body = Html(format!(
            r#"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{reason}</title>
<link rel="stylesheet" href="/css/core/fonts.css">
<link rel="stylesheet" href="/css/admin-bundle.css">
</head><body style="display:grid;place-items:center;min-height:100vh;margin:0;background:var(--sp-bg-canvas)">
<main style="max-width:28rem;padding:2rem 2.5rem;background:var(--sp-bg-surface);border:1px solid var(--sp-border-subtle);border-radius:0 0.375rem 1.125rem 0;text-align:center">
<p style="font-size:2.5rem;margin:0" aria-hidden="true">{status_code}</p>
<h1 style="font-size:1.25rem;margin:0.5rem 0">{reason}</h1>
<p style="color:var(--sp-text-secondary)">{message}</p>
<p><a href="/admin/profile" style="color:var(--sp-accent-text)">&larr; Back to the dashboard</a></p>
</main></body></html>"#,
            status_code = status.as_u16(),
            reason = status.canonical_reason().unwrap_or("Error"),
            message = html_escape(&message)
        ));
        (status, body).into_response()
    }
}

impl<E: Into<AdminError>> From<E> for AdminHtmlError {
    fn from(value: E) -> Self {
        Self(value.into())
    }
}

pub type AdminHtmlResult<T> = Result<T, AdminHtmlError>;
