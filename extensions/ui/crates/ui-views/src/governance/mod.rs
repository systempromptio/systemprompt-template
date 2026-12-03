//! Governance as the person meets it, never as a page to go to:
//!
//! one quiet live line ([`live_line`]: a status dot, the instance and the sync
//! state) for the session header, and the inspector's [`detail`] of the rules
//! in force, the recent decisions and, for each denial, the rule, its scope and
//! how to ask for access.
//!
//! A refusal by policy is a designed state that the other view groups reuse,
//! never an error dump.

mod bindings;
pub mod cards;
mod centre;
mod decision;
mod detail;
mod line;
#[cfg(test)]
mod locale_tests;
mod model;
mod rows;
mod section;
mod states;
mod strings;
mod table;

pub use bindings::{governance_bindings, governance_bindings_in};
pub use centre::{DECISION_SEARCH_KEY, DECISIONS_TABLE_KEY, governance_centre};
pub use decision::{DECISION_KEY, decision_detail};
pub use detail::{GOVERNANCE_KEY, detail};
pub use line::{LIVE_LINE_KEY, line_label, live_line};
pub use model::{
    AppliedRule, DecisionFilter, DecisionsWide, GovernanceDetail, GovernorDecision, LastDecision,
    LiveLine, PolicyRefusal, PolicySource,
};
pub use rows::{action_chip, action_tone};
pub use section::{GovernanceFrame, action, drawn, narrow, page_load, policy_source};
pub use states::{
    Failure, PageLoad, failed, failed_in, icon_hit, icon_size, muted_line, refused, refused_in,
    skeleton_rows, skeleton_rows_in, stale_line, stale_line_in, touch_height, two_line_height,
};
pub(crate) use strings::ask_access;
pub use strings::{ASK_ACCESS, action_word, ago_in, ago_words, source as source_words};

use systemprompt_screens::governance::Fix;
use systemprompt_ui_components::theme::rune::TextEdit;

use crate::transcript::RowRef;

/// What a press or a key in a governance view asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GovernanceIntent {
    FixSync(Fix),
    OpenInstance,
    AskForAccess(RowRef),
    OpenRule(RowRef),
    OpenDecision(RowRef),
    OpenRules,
    RetryLoad,
    SearchDecisions,
    ClearDecisionSearch,
    ShowAllDecisions,
    ShowAllowed,
    ShowDenied,
    ShowThisSession,
}

/// How a governance view hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, GovernanceIntent);

/// The host's lens onto the search field's text and its intent handler.
#[derive(Debug)]
pub struct GovernanceHost<S> {
    pub search: fn(&mut S) -> &mut TextEdit,
    pub send: Dispatch<S>,
}

impl<S> Clone for GovernanceHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for GovernanceHost<S> {}
