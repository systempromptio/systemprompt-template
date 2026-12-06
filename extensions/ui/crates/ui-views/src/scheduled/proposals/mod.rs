//! The card an agent's routine proposal draws in the conversation dock.
//!
//! When an agent proposes a new routine, a change to one, its deletion, a
//! run of a routine that does not ask, or a change of the background
//! setting, this card stands where the composer was. It says what would
//! happen, shows a change field by field as before and after, warns when
//! the routine acts without asking, lists credentials still to create, and
//! offers Accept, Edit before accepting and Reject with a reason.

mod bindings;
mod card;
mod parts;
mod words;

pub use bindings::routine_proposal_bindings_in;
pub use card::{ProposalFields, routine_proposal_card};
pub(crate) use words::ProposalWords;

use systemprompt_ui_components::locale::{Catalogue, Locale};

use crate::transcript::RowRef;

/// What the agent proposes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProposalKind {
    Create,
    Update,
    Delete,
    Run,
    Settings,
}

impl ProposalKind {
    #[must_use]
    pub const fn editable(self) -> bool {
        matches!(self, Self::Create | Self::Update)
    }
}

/// A field of a routine as the card names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProposalField {
    Routine,
    Schedule,
    Place,
    Permissions,
    Folder,
    Connectors,
    Notify,
    Runs,
    Check,
    Retry,
    Background,
    Origin,
    Event,
    Command,
}

/// A field's value: the routine's own text, a switch, or nothing set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProposalValue {
    Text(String),
    Switch(bool),
    Unset,
    Retry { attempts: u32, minutes: u32 },
    Withheld(String),
}

/// One field of the proposal; `before` is set when an update changes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposalChange {
    pub field: ProposalField,
    pub value: ProposalValue,
    pub before: Option<ProposalValue>,
}

/// What the card warns about before it is accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProposalWarning {
    Bypass,
    Command,
    AsksEachRun,
}

/// Where the card stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ProposalStage {
    #[default]
    Asking,
    Editing,
    Rejecting,
    Sending,
    Failed {
        cause: String,
    },
    Accepted,
    Rejected {
        reason: Option<String>,
    },
    CloudWaiting,
    CloudUnavailable,
}

/// One routine proposal as the dock draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutineProposal {
    pub id: RowRef,
    pub kind: ProposalKind,
    pub name: String,
    pub changes: Vec<ProposalChange>,
    pub instructions: Option<String>,
    pub warnings: Vec<ProposalWarning>,
    pub missing: Vec<String>,
    pub input: String,
    pub input_open: bool,
    pub stage: ProposalStage,
    pub locale: Locale,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoutineProposalIntent {
    Accept(RowRef),
    Edit(RowRef),
    CancelEdit(RowRef),
    OpenReject(RowRef),
    CancelReject(RowRef),
    Reject { row: RowRef, reason: Option<String> },
    ToggleInput(RowRef),
    OpenCredentials(RowRef),
}

// Why: the message a chat made to set up a task opens with, sent as the
// person's own, in the language the app speaks.
#[must_use]
pub fn setup_prompt(locale: Locale) -> &'static str {
    ProposalWords::SetupPrompt.text(locale)
}

impl RoutineProposalIntent {
    // Why: a plain reject for the palette; the reason stage sends its text.
    #[must_use]
    pub const fn reject(row: RowRef) -> Self {
        Self::Reject { row, reason: None }
    }
}
