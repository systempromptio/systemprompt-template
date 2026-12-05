//! The thing a chat session is working on beside the conversation, and the
//! receipt a document tool leaves for the working pane.
//!
//! A desktop session can be bound to one [`WorkContext`]: the document,
//! artifact, fact, decision or notice open in the working pane. The agent is
//! told about it in its system prompt and its document edits default to it. A
//! document edit answers a [`DocumentEditReceipt`] in the tool result's
//! metadata, so a pane reacts to the proposal without reading the tool's text.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

mod context;
mod receipt;

pub use context::WorkContext;
pub use receipt::DocumentEditReceipt;
