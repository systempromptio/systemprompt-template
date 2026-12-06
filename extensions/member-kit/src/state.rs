//! [`Shared`]: a member runtime the provide fn stores as `Arc<T>`, extracted as route state.

use std::sync::Arc;

use systemprompt_extension::prelude::{FromState, MissingDependency, Resolved};

#[derive(Debug)]
// Why: lint-ok: core-duplicate a route-state extractor, not engine MCP state
pub struct Shared<T>(pub Arc<T>);

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<T: Send + Sync + 'static> FromState for Shared<T> {
    fn from_state(r: &Resolved<'_>) -> Result<Self, MissingDependency> {
        Ok(Self(r.get::<Arc<T>>()?))
    }
}
