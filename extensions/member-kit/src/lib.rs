//! Scaffolding the site members share: id newtypes, error mapping, the optional notifier, shared runtime state and the MCP toolset shell.

mod error;
mod ids;
mod notify;
mod state;
mod toolset;

pub use error::{MemberError, into_mcp, respond};
pub use notify::OptionalNotifier;
pub use state::Shared;

#[doc(hidden)]
pub mod __private {
    pub use async_trait;
    pub use axum;
    pub use rmcp;
    pub use systemprompt_extension::mcp::{McpToolHandler, McpToolset, ToolsetCall, execute};
}
