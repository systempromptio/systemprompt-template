//! The phone as the host of the Governance section: it lends the section's
//! state, hands a read to the client as an intent, and shows a decision on a
//! page pushed over the list.
//!
//! The rules are written on the desktop and the instance offers no access
//! request, so each is refused with the capability withheld.

use systemprompt_ui_sections::governance::{
    self, GovernanceAnswer, GovernanceAsked, GovernanceCapability, GovernanceIntent,
    GovernancePort, GovernanceProblem, GovernanceRequest, GovernanceState,
};
use systemprompt_ui_sections::row::RowRef;

use super::{Intent, PhoneState};
use crate::route::Screen;

/// What Governance asks the client for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GovernanceCall {
    Read,
    Older,
}

fn withhold(s: &mut PhoneState, asked: GovernanceAsked, capability: GovernanceCapability) {
    let problem = GovernanceProblem::Withheld { capability };
    governance::answer(s, GovernanceAnswer::Refused { asked, problem });
}

impl GovernancePort for PhoneState {
    fn governance(&mut self) -> &mut GovernanceState {
        &mut self.governance
    }

    fn request(&mut self, request: GovernanceRequest) {
        match request {
            GovernanceRequest::Read => self.send(Intent::Governance(GovernanceCall::Read)),
            GovernanceRequest::Older => self.send(Intent::Governance(GovernanceCall::Older)),
            GovernanceRequest::Open(at) => self.routes.push(Screen::Decision(at.0)),
            GovernanceRequest::Close => {},
            GovernanceRequest::Rules(_) => {
                withhold(self, GovernanceAsked::Rules, GovernanceCapability::Rules);
            },
            GovernanceRequest::AskAccess(_) => {
                withhold(self, GovernanceAsked::Access, GovernanceCapability::Access);
            },
        }
    }
}

impl PhoneState {
    // Why: a press in Governance, handed to its section.
    pub fn governance_intent(&mut self, intent: GovernanceIntent) {
        governance::dispatch(self, intent);
    }

    // Why: a decision a link names opens once the read lists it; until then
    // the list stands.
    pub fn open_decision(&mut self, id: String) {
        self.governance_intent(GovernanceIntent::Open(RowRef(id)));
    }

    // Why: back puts the filter sheet away before it leaves the page.
    pub(super) fn governance_back(&mut self) -> bool {
        let choosing = self.governance.choosing_filter;
        if choosing {
            self.governance_intent(GovernanceIntent::CloseFilter);
        }
        choosing
    }
}
