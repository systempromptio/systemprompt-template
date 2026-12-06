//! The desktop as Governance's host: the window lends the section's state
//! and carries each request out: a read over the settings files and the
//! governor's log, a decision opened in the working pane, the rules where
//! Settings lists them. What the instance offers no route for is refused
//! with the capability withheld.

use systemprompt_ui_sections::governance::{
    GovernanceAnswer, GovernanceAsked, GovernanceCapability, GovernancePort, GovernanceProblem,
    GovernanceRequest, GovernanceState, answer,
};
use systemprompt_ui_views::settings::SettingsSection;

use super::super::LiveApp;
use super::governance_intents::{open_decision, read_now};

fn withhold(app: &mut LiveApp, asked: GovernanceAsked, capability: GovernanceCapability) {
    let problem = GovernanceProblem::Withheld { capability };
    answer(app, GovernanceAnswer::Refused { asked, problem });
}

impl GovernancePort for LiveApp {
    fn governance(&mut self) -> &mut GovernanceState {
        &mut self.governance.section
    }

    fn request(&mut self, request: GovernanceRequest) {
        match request {
            GovernanceRequest::Read => read_now(self),
            // Why: a read lists every decision the window shows, so none
            // is older.
            GovernanceRequest::Older => withhold(
                self,
                GovernanceAsked::Older,
                GovernanceCapability::Decisions,
            ),
            GovernanceRequest::Open(at) => open_decision(self, &at),
            // Why: the working pane closes its own subject.
            GovernanceRequest::Close => {},
            // Why: a rule is written where Settings lists the permission
            // rules.
            GovernanceRequest::Rules(_) => {
                self.open_settings(Some(SettingsSection::Permissions));
            },
            // Why: the instance offers no access request route (N13).
            GovernanceRequest::AskAccess(_) => {
                withhold(self, GovernanceAsked::Access, GovernanceCapability::Access)
            },
        }
    }
}
