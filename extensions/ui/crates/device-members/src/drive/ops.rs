//! [`ProposeOp`]: the edit operations `drive_propose_edit` offers the model,
//! a subset of the document store's [`EditOp`] vocabulary with the same
//! wire shape (an object tagged by `op`).
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use systemprompt::models::documents::{ContentAs, EditOp, NodeKind, NodeTarget};

/// One edit operation, in the order the proposal applies them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum ProposeOp {
    #[schemars(description = "Replace the text of one node.")]
    ReplaceText {
        #[schemars(description = "The node id from drive_read, or {\"find\": \"<quoted text>\"}.")]
        node: NodeTarget,
        #[schemars(description = "The node's hash from drive_read; needed when `node` is an id.")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expected_hash: Option<String>,
        #[schemars(description = "The node's new text.")]
        text: String,
    },
    #[schemars(description = "Insert a paragraph after one node.")]
    InsertAfter {
        #[schemars(description = "The node id from drive_read, or {\"find\": \"<quoted text>\"}.")]
        node: NodeTarget,
        #[schemars(description = "The new paragraph's text.")]
        text: String,
    },
    #[schemars(description = "Delete one node.")]
    Delete {
        #[schemars(description = "The node id from drive_read, or {\"find\": \"<quoted text>\"}.")]
        node: NodeTarget,
        #[schemars(description = "The node's hash from drive_read; needed when `node` is an id.")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expected_hash: Option<String>,
    },
    #[schemars(description = "Add Markdown at the end of the document.")]
    AppendMarkdown {
        #[schemars(description = "The Markdown to add.")]
        markdown: String,
    },
    #[schemars(description = "Replace one exact, unique run of text anywhere in the document.")]
    StrReplace {
        #[schemars(description = "The text as it is now; it must occur once.")]
        old_str: String,
        #[schemars(description = "Its replacement.")]
        new_str: String,
    },
}

impl From<ProposeOp> for EditOp {
    fn from(op: ProposeOp) -> Self {
        match op {
            ProposeOp::ReplaceText {
                node,
                expected_hash,
                text,
            } => Self::ReplaceText {
                node,
                expected_hash,
                text,
                content_as: ContentAs::Text,
            },
            ProposeOp::InsertAfter { node, text } => Self::InsertAfter {
                node,
                kind: NodeKind::Paragraph,
                text,
                content_as: ContentAs::Text,
            },
            ProposeOp::Delete {
                node,
                expected_hash,
            } => Self::Delete {
                node,
                expected_hash,
            },
            ProposeOp::AppendMarkdown { markdown } => Self::AppendMarkdown { markdown },
            ProposeOp::StrReplace { old_str, new_str } => Self::StrReplace { old_str, new_str },
        }
    }
}
