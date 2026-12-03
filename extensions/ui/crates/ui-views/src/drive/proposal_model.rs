//! A proposed change to the open document as plain data: where it stands,
//! its tracked lines and the card the review draws for it.

use systemprompt_identifiers::DocumentProposalId;

/// Where a proposal stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProposalState {
    Open,
    Accepting,
    Rejecting,
    Conflict { reason: String },
    // Why: the server answered that this credential may not review; the
    // card falls back to the browser, where the person is signed in.
    Refused,
    Failed { reason: String },
}

impl ProposalState {
    #[must_use]
    pub const fn busy(&self) -> bool {
        matches!(self, Self::Accepting | Self::Rejecting)
    }
}

/// How a tracked line reads against the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProposalLineKind {
    Context,
    Insert,
    Delete,
}

/// One tracked line of a proposal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposalLine {
    pub kind: ProposalLineKind,
    pub text: String,
}

/// One proposed change, as plain data the host reads from the document's
/// store. `opened` is already in words ("2 minutes ago").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposalCard {
    pub id: DocumentProposalId,
    pub author: String,
    pub agent: bool,
    pub message: Option<String>,
    pub opened: String,
    pub state: ProposalState,
    pub lines: Vec<ProposalLine>,
}
