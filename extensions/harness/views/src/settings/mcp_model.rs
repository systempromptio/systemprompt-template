//! The MCP servers page's content without a window.
//!
//! No project, loading, a
//! failed load or the servers with the ones the instance manages, how a
//! refresh and its answer move between them, and how one server's status reads.

use systemprompt_engine::mcp::{ServerStatus, StatusMap};
use systemprompt_harness_shared::Tone;

use crate::strings::settings as text;

#[derive(Debug, Clone, PartialEq)]
pub enum McpContent {
    NoProject,
    Loading,
    Failed,
    Ready {
        servers: StatusMap,
        managed: Vec<String>,
    },
}

impl McpContent {
    #[must_use]
    pub fn reloading(self) -> Self {
        match self {
            ready @ Self::Ready { .. } => ready,
            _ => Self::Loading,
        }
    }

    pub fn settled<E>(result: Result<(StatusMap, Vec<String>), E>) -> Self {
        match result {
            Ok((servers, managed)) => Self::Ready { servers, managed },
            Err(_) => Self::Failed,
        }
    }

    pub fn is_managed(managed: &[String], name: &str) -> bool {
        managed.iter().any(|known| known == name)
    }
}

pub fn status_view(status: &ServerStatus) -> (Tone, String, bool) {
    match status {
        ServerStatus::Connecting => (Tone::Info, text::STATUS_CONNECTING.to_owned(), true),
        ServerStatus::Connected { tools } => (Tone::Success, text::connected(*tools), false),
        ServerStatus::Failed { error } => (
            Tone::Danger,
            text::with_detail(text::STATUS_FAILED, error),
            false,
        ),
        ServerStatus::Disabled => (Tone::Neutral, text::STATUS_DISABLED.to_owned(), false),
        ServerStatus::NeedsAuth => (Tone::Warning, text::STATUS_NEEDS_AUTH.to_owned(), false),
    }
}
