//! [`DocumentEditReceipt`]: the typed metadata of a document tool's
//! result.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use systemprompt::identifiers::{
    DocumentCommentId, DocumentId, DocumentProposalId, DocumentRevisionId,
};

/// What a document tool left behind or named: a proposal waiting for the
/// person, a revision that landed, a document created, a comment added, or a
/// document read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum DocumentEditReceipt {
    Proposed {
        document_id: DocumentId,
        proposal_id: DocumentProposalId,
        revision_id: DocumentRevisionId,
    },
    Landed {
        document_id: DocumentId,
        revision_id: DocumentRevisionId,
    },
    Created {
        document_id: DocumentId,
        revision_id: DocumentRevisionId,
    },
    Commented {
        document_id: DocumentId,
        comment_id: DocumentCommentId,
    },
    Read {
        document_id: DocumentId,
        revision_id: DocumentRevisionId,
    },
}

impl DocumentEditReceipt {
    #[must_use]
    pub const fn document_id(&self) -> &DocumentId {
        match self {
            Self::Proposed { document_id, .. }
            | Self::Landed { document_id, .. }
            | Self::Created { document_id, .. }
            | Self::Commented { document_id, .. }
            | Self::Read { document_id, .. } => document_id,
        }
    }

    #[must_use]
    pub const fn proposal_id(&self) -> Option<&DocumentProposalId> {
        match self {
            Self::Proposed { proposal_id, .. } => Some(proposal_id),
            Self::Landed { .. }
            | Self::Created { .. }
            | Self::Commented { .. }
            | Self::Read { .. } => None,
        }
    }
}
