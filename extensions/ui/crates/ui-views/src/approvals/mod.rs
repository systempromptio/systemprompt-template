//! The approvals page: the requests waiting on the person, most urgent first,
//! then the decisions taken recently, each row opening its request.
//!
//! Loading is skeleton rows at the row's own height; nothing waiting and
//! nothing decided is one muted line; a first read that failed or a refusal by
//! policy each say why with one way forward; a list kept after a failed refresh
//! is drawn under one quiet line saying when and why.
//!
//! The host reads its approvals into an [`ApprovalsModel`]; a press hands it
//! an [`ApprovalsIntent`]. The request itself is answered in the composer's
//! place (`crate::docks::slot_view`).

mod bindings;
#[cfg(test)]
mod locale_tests;
mod row;
mod strings;
mod view;

pub use bindings::{approvals_bindings, approvals_bindings_in};
pub use view::{APPROVALS_HEADING, APPROVALS_KEY, approvals};

use systemprompt_screens::governance::Ago;
use systemprompt_ui_components::locale::Locale;

use crate::governance::PageLoad;
use crate::transcript::{ApprovalDecision, RowRef};

/// A request waiting on the person: the tool it holds, the redacted
/// subject, the agent that asked and how long until it lapses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingApproval {
    pub call: RowRef,
    pub tool: String,
    pub summary: String,
    pub agent: String,
    pub lapses_in_ms: i64,
}

/// How a recent request ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecentOutcome {
    Decided(ApprovalDecision),
    DecidedElsewhere(ApprovalDecision),
    TimedOut,
}

/// A request decided, or lapsed, recently.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecentApproval {
    pub call: RowRef,
    pub tool: String,
    pub summary: String,
    pub outcome: RecentOutcome,
    pub ago: Ago,
}

/// The page's model. `waiting` is drawn most urgent first whatever its
/// order; `recent` is drawn in its order, newest first as the host reads it.
/// `locale` is the language the page speaks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApprovalsModel {
    pub load: PageLoad,
    pub waiting: Vec<WaitingApproval>,
    pub recent: Vec<RecentApproval>,
    pub locale: Locale,
}

/// What a press on the approvals page asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovalsIntent {
    Open(RowRef),
    Refresh,
}

/// How the approvals page hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, ApprovalsIntent);
