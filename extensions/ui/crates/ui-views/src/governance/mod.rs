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
mod detail;
mod line;
mod model;
mod rows;
mod states;
mod strings;

pub use bindings::governance_bindings;
pub use detail::{GOVERNANCE_KEY, detail};
pub use line::{LIVE_LINE_KEY, line_label, live_line};
pub use model::{
    AppliedRule, GovernanceDetail, GovernorDecision, LastDecision, LiveLine, PolicyRefusal,
    PolicySource,
};
pub use rows::{action_chip, action_tone};
pub use states::{
    Failure, PageLoad, failed, icon_hit, icon_size, muted_line, refused, skeleton_rows, stale_line,
    touch_height, two_line_height,
};
pub use strings::{ASK_ACCESS, action_word, ago_words, source as source_words};

use systemprompt_screens::governance::Fix;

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
}

/// How a governance view hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, GovernanceIntent);
