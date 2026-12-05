//! [`WorkContext`]: what a session is bound to in the working pane.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use systemprompt::identifiers::{ArtifactId, DocumentId, DocumentRevisionId};

/// The subject open in the working pane beside a chat session.
///
/// A `Document` names the revision the person is looking at when it is
/// known; an edit proposed in the session is written against it. A
/// `Section` is a whole destination (the Drive, the Brain, Governance, the
/// Inbox) rather than one thing in it; `key` is the destination's stable id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WorkContext {
    Document {
        id: DocumentId,
        title: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        revision: Option<DocumentRevisionId>,
    },
    Artifact {
        id: ArtifactId,
        title: String,
    },
    Fact {
        id: String,
        title: String,
    },
    Decision {
        id: String,
        title: String,
    },
    Notice {
        id: String,
        title: String,
    },
    Section {
        key: String,
        title: String,
    },
}

impl WorkContext {
    #[must_use]
    pub fn title(&self) -> &str {
        match self {
            Self::Document { title, .. }
            | Self::Artifact { title, .. }
            | Self::Fact { title, .. }
            | Self::Decision { title, .. }
            | Self::Notice { title, .. }
            | Self::Section { title, .. } => title,
        }
    }

    #[must_use]
    pub const fn document(&self) -> Option<(&DocumentId, Option<&DocumentRevisionId>)> {
        match self {
            Self::Document { id, revision, .. } => Some((id, revision.as_ref())),
            Self::Artifact { .. }
            | Self::Fact { .. }
            | Self::Decision { .. }
            | Self::Notice { .. }
            | Self::Section { .. } => None,
        }
    }
}
