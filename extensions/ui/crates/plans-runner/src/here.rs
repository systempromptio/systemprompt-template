//! A phase whose executor is `here` is carried out by the conversation's
//! own session.
//!
//! Core's `RunExecutor` starts new sessions only, so the host that can prompt a
//! conversation attaches this port; with none attached a `here` phase is
//! withheld, never started elsewhere.

use std::path::Path;

use async_trait::async_trait;

#[async_trait]
pub trait HerePrompt: Send + Sync {
    async fn prompt(
        &self,
        conversation: &str,
        directory: &Path,
        text: String,
    ) -> Result<(), String>;
}
