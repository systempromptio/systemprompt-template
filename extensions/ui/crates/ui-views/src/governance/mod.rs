//! Governance as the person meets it: one calm live line (the instance, its
//! sync state with a rolling age, and where the policy comes from) for the
//! sidebar foot and the session header, and the inspector's detail of what
//! rules apply to this session, the recent decisions and, for each denial,
//! the rule, its scope and how to ask for access. A refusal by policy is a
//! designed state that the other view groups reuse, never an error dump.

mod bindings;
mod detail;
mod line;
mod model;
mod rows;
mod states;
mod strings;

pub use bindings::governance_bindings;
pub use detail::{GOVERNANCE_KEY, governance_detail};
pub use line::{LIVE_LINE_KEY, live_line};
pub use model::{AppliedRule, Decision, GovernanceDetail, LiveLine, PolicyRefusal, PolicySource};
pub use states::{
    PageLoad, failed, offline, refused, skeleton_rows, touch_height, two_line_height,
};
pub use strings::{ASK_ACCESS, action_word, ago_words, source as source_words};

use systemprompt_harness::client::screen::governance::Fix;

use crate::transcript::RowRef;

/// What a press or a key in a governance view asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GovernanceIntent {
    FixSync(Fix),
    OpenInstance,
    AskForAccess(RowRef),
    OpenRule(RowRef),
    OpenRules,
    RetryLoad,
}

/// How a governance view hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, GovernanceIntent);
