//! Helpers shared across admin handlers.

use std::path::PathBuf;

use axum::Extension;
use axum::extract::FromRequestParts;
use axum::extract::rejection::ExtensionRejection;
use axum::http::HeaderMap;
use axum::http::request::Parts;
use serde::Serialize;

use crate::env::AdminEnv;
use crate::error::{AdminError, AdminResult};
use crate::types::UserContext;

// Why: the install's environment and the signed-in caller — the two request
// extensions every admin write handler reads — taken as one extractor so a
// handler's argument list is the request's own inputs.
#[derive(Debug, Clone)]
pub(crate) struct Caller {
    pub(crate) env: AdminEnv,
    pub(crate) user: UserContext,
}

impl<S: Send + Sync> FromRequestParts<S> for Caller {
    type Rejection = ExtensionRejection;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Extension(env) = Extension::<AdminEnv>::from_request_parts(parts, state).await?;
        let Extension(user) = Extension::<UserContext>::from_request_parts(parts, state).await?;
        Ok(Self { env, user })
    }
}

// Why: built only by `AdminError::into_response`, so a status and its body
// cannot be chosen independently of each other.
#[derive(Debug, Serialize)]
pub(crate) struct ErrorBody {
    pub error: String,
}

// Why: the tree the instance is actually serving — the composition of the
// baked tree and every pinned bundle when the profile lists sources, the
// baked tree alone otherwise. Every catalog page reads through here, which
// is what makes a bundled marketplace visible in the console.
pub(crate) fn get_services_path(env: &AdminEnv) -> PathBuf {
    env.active_services_root()
}

// Why: the composed root is a content-addressed overlay the next refresh
// replaces, so anything that edits a file must edit the baked tree.
pub(crate) fn get_baked_services_path(env: &AdminEnv) -> PathBuf {
    env.baked_services_root()
}

// Why: the gateway editor writes the services file the loader reads, never the
// profile — the routes are implementation configuration shipped with the image.
pub(crate) fn get_gateway_file_path(env: &AdminEnv) -> PathBuf {
    get_baked_services_path(env).join("ai").join("gateway.yaml")
}

// Why: every browser-driven mutation is same-origin; a cross-site form post
// carries a foreign `Origin` and is refused before any state is read.
pub(crate) fn require_write_origin(env: &AdminEnv, headers: &HeaderMap) -> AdminResult<()> {
    let expected = url::Url::parse(&env.config().api_external_url)
        .map_err(AdminError::internal)?
        .origin()
        .ascii_serialization();
    if headers.get("origin").and_then(|v| v.to_str().ok()) != Some(expected.as_str()) {
        return Err(AdminError::Forbidden(
            "Same-origin browser request required".to_owned(),
        ));
    }
    Ok(())
}
