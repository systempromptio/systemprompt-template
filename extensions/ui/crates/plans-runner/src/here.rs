//! A phase whose executor is `here` is carried out by the conversation's
//! own session.
//!
//! Core's `RunExecutor` starts new sessions only, so the host that can prompt a
//! conversation attaches this port; with none attached a `here` phase is
//! withheld, never started elsewhere.

use std::error::Error;
use std::path::Path;

use async_trait::async_trait;

/// Why the conversation's session did not take a `here` phase's prompt.
#[derive(Debug, thiserror::Error)]
#[error("the conversation's session refused the prompt: {cause}")]
pub struct HereRefused {
    #[source]
    pub cause: Box<dyn Error + Send + Sync>,
}

/// The port a host attaches to prompt a conversation. `#[async_trait]`: the
/// plans handle holds it as `Arc<dyn HerePrompt>`, so it is dyn-compatible.
#[async_trait]
pub trait HerePrompt: Send + Sync {
    async fn prompt(
        &self,
        conversation: &str,
        directory: &Path,
        text: String,
    ) -> Result<(), HereRefused>;
}
