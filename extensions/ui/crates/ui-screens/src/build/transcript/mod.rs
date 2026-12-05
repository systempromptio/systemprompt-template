//! The transcript's order-keeping edits.
//!
//! Edits to a session's messages and their parts keep order and carry the
//! effect each edit had. What a tool call shows in its row is
//! `systemprompt_models::session::transcript`, re-exported here at its old
//! path. The edits work on the engine store's messages and need
//! `client-screens`.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

#[cfg(feature = "client-screens")]
mod edit;

#[cfg(feature = "client-screens")]
pub use edit::{
    ModelEffect, append_delta, message_mut, remove_by, remove_message, remove_part, upsert_message,
    upsert_part,
};
pub use systemprompt_models::session::transcript::{
    Outcome, Phase, TodoLine, TodoProgress, ToolKind, ToolSummary, child_session, exit_code,
    metadata, metadata_text, output, summarize, todo_progress, todos, truncate,
};
