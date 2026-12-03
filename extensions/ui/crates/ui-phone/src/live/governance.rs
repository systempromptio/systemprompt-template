//! Governance's requests. The phone's client (`systemprompt-mobile`) at the
//! pinned core has no governance surface, so each read is answered as
//! withheld on this phone, with the reason said on the page.

use std::sync::Arc;

use systemprompt_ui_sections::governance::{
    Asked, Capability, GovernanceAnswer, GovernanceProblem,
};

use super::{Inner, Update};
use crate::state::governance::GovernanceCall;

// Why: owed to the core pin: `App::governance` (snapshot, watch, refresh,
// more) exists on core's next commit. Until the pin carries it every read
// says so.
pub(super) fn run(inner: &Arc<Inner>, call: GovernanceCall) {
    let asked = match call {
        GovernanceCall::Read => Asked::Read,
        GovernanceCall::Older => Asked::Older,
    };
    let problem = GovernanceProblem::Withheld {
        capability: Capability::Decisions,
    };
    let answer = GovernanceAnswer::Refused { asked, problem };
    inner.push(Update::Governance(Box::new(answer)));
}
