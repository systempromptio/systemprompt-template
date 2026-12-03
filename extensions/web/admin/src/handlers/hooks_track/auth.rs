//! Hook token validation for `/hooks/track`.
//!
//! Hook JWTs carry `aud=hook` and scope `hook:track`, distinct from the API and
//! plugin audiences.

use crate::error::{AdminError, AdminResult};
use axum::http::HeaderMap;
use std::sync::Arc;
use systemprompt::identifiers::{PluginId, UserId};
use systemprompt::models::auth::TokenAuthority;
use systemprompt_security::HookTokenValidator;

pub(super) fn extract_and_validate_jwt(
    tokens: &Arc<dyn TokenAuthority>,
    headers: &HeaderMap,
) -> AdminResult<(UserId, PluginId, String)> {
    let token = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or_else(|| AdminError::Unauthorized("Missing Authorization header".to_owned()))?;
    // Why: `None` skips the request-vs-claim plugin_id cross-check — this
    // endpoint takes no plugin_id path/query binding to compare against.
    let claims = HookTokenValidator::new(Arc::clone(tokens))
        .validate_track(token, None)
        .map_err(AdminError::unauthenticated)?;
    Ok((claims.subject, claims.plugin_id, token.to_owned()))
}
