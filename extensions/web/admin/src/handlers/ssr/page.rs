//! The per-request values every server-rendered admin page reads.

use axum::Extension;
use axum::extract::FromRequestParts;
use axum::extract::rejection::ExtensionRejection;
use axum::http::request::Parts;

use crate::env::AdminEnv;
use crate::templates::AdminTemplateEngine;
use crate::types::{MarketplaceContext, UserContext};

// Why: The install's environment, who is looking, what marketplace scope they
// hold, and the engine that renders for them — the request extensions every
// SSR handler needs
// before it can render anything, taken as one extractor so a handler's
// argument list is the page's own inputs.
#[derive(Debug, Clone)]
pub(crate) struct Page {
    pub(crate) env: AdminEnv,
    pub(crate) engine: AdminTemplateEngine,
    pub(crate) user: UserContext,
    pub(crate) marketplace: MarketplaceContext,
}

impl<S: Send + Sync> FromRequestParts<S> for Page {
    type Rejection = ExtensionRejection;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Extension(env) = Extension::<AdminEnv>::from_request_parts(parts, state).await?;
        let Extension(engine) =
            Extension::<AdminTemplateEngine>::from_request_parts(parts, state).await?;
        let Extension(user) = Extension::<UserContext>::from_request_parts(parts, state).await?;
        let Extension(marketplace) =
            Extension::<MarketplaceContext>::from_request_parts(parts, state).await?;
        Ok(Self {
            env,
            engine,
            user,
            marketplace,
        })
    }
}
