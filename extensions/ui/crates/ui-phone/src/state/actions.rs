//! What a press does: the local change at once (a push, the drawer, a
//! confirm step, a haptic) and the intent queued for the client.

use systemprompt_identifiers::ContextId;
use systemprompt_ui_components::theme::rune::TextEdit;
use systemprompt_ui_sections::approvals::{self, ApprovalsIntent};
use systemprompt_ui_sections::brain::{self, BrainIntent};
use systemprompt_ui_sections::knowledge::KnowledgeIntent;
use systemprompt_ui_sections::governance::{self, GovernanceIntent};
use systemprompt_ui_sections::notifications::{self, NotificationIntent};
use systemprompt_ui_sections::settings::SettingsIntent;

use super::{Intent, PhoneState};
use crate::route::{Destination, Screen};

#[expect(clippy::needless_pass_by_ref_mut, reason = "a Rune view signature")]
fn take_text(edit: &mut TextEdit) -> Option<String> {
    let text = edit.text.trim().to_owned();
    if text.is_empty() { None } else { Some(text) }
}

impl PhoneState {
    // Why: back: closes the drawer, then a confirm step, then pops a pushed
    // page. False when there was nothing to go back from.
    pub fn back(&mut self) -> bool {
        if self.drawer.is_open() {
            self.drawer.close();
            return true;
        }
        if self.approvals.confirm.is_some() {
            self.approvals_intent(ApprovalsIntent::CancelWiden);
            return true;
        }
        if self.approvals.reasoning.is_some() {
            self.approvals_intent(ApprovalsIntent::CancelReason);
            return true;
        }
        if self.confirm_cancel {
            self.confirm_cancel = false;
            return true;
        }
        if self.settings.page.sheet.is_some() {
            self.settings_intent(SettingsIntent::CloseSheet);
            return true;
        }
        if self.scheduled_back()
            || self.drive_back()
            || self.governance_back()
            || self.brain_back()
            || self.knowledge_back()
            || self.conversation_back()
        {
            return true;
        }
        let leaving = self.routes.top().clone();
        if !self.routes.back() {
            return false;
        }
        match leaving {
            Screen::Approval(_) => self.approvals_intent(ApprovalsIntent::Close),
            Screen::Notice(_) => self.notice_intent(NotificationIntent::CloseOpening),
            Screen::Decision(_) => self.governance_intent(GovernanceIntent::Close),
            Screen::Fact(_) => self.brain_intent(BrainIntent::Close),
            Screen::KnowledgeDocument(_) => self.knowledge_intent(KnowledgeIntent::Close),
            Screen::Run(_) => self.send(Intent::CloseRun),
            Screen::Setting(_) => self.follow_settings_route(),
            Screen::Chat => self.new_chat(),
            _ => {},
        }
        true
    }

    pub const fn toggle_drawer(&mut self) {
        self.drawer.toggle();
    }

    // Why: chooses a destination: the stack starts again from it.
    pub fn go(&mut self, destination: Destination) {
        self.drawer.close();
        self.settings.page.sheet = None;
        self.go_root(destination.screen());
        self.follow_settings_route();
    }

    // Why: the stack starts again from `screen`, which reads what it shows;
    // the inbox and the approvals queue are entered through their sections.
    pub(crate) fn go_root(&mut self, screen: Screen) {
        self.routes.reset(screen.clone());
        match screen {
            Screen::Inbox => notifications::enter(self, self.locale),
            Screen::Approvals => approvals::enter(self, self.locale),
            Screen::Governance => governance::enter(self, self.locale),
            Screen::Brain => brain::enter(self, self.locale),
            screen => {
                let entered = screen.clone();
                self.send(Intent::Refresh(screen));
                match entered {
                    Screen::Schedules => self.enter_schedules(),
                    Screen::Documents => self.enter_drive(),
                    _ => {},
                }
            },
        }
    }

    pub fn open_run(&mut self, id: ContextId) {
        self.confirm_cancel = false;
        self.routes.push(Screen::Run(id.clone()));
        self.send(Intent::OpenRun(id));
    }

    // Why: cancel asks once, then is sent and shown in flight until the
    // instance confirms.
    pub fn cancel_run(&mut self) {
        if self.confirm_cancel {
            self.confirm_cancel = false;
            self.send(Intent::CancelRun);
        } else {
            self.confirm_cancel = true;
        }
    }

    pub fn steer_run(&mut self) {
        if let Some(text) = take_text(&mut self.steer) {
            self.send(Intent::SteerRun(text));
        }
    }

    pub fn submit_address(&mut self) {
        if let Some(address) = take_text(&mut self.address) {
            self.send(Intent::SubmitAddress(address));
        }
    }

    pub fn submit_pairing(&mut self) {
        if let Some(code) = take_text(&mut self.pairing) {
            self.send(Intent::PairingCode(code));
        }
    }
}

// Why: what a host hands back to the phone: a browser redirect, a scanned
// code, a push token.
impl PhoneState {
    pub fn browser_returned(&mut self, redirect: String) {
        self.send(Intent::BrowserReturned(redirect));
    }

    pub fn pairing_scanned(&mut self, code: String) {
        let Some(code) = self.remote_scanned(code) else {
            return;
        };
        self.pairing = TextEdit::new(code.clone());
        self.camera = crate::model::Camera::Off;
        self.send(Intent::PairingCode(code));
    }

    pub fn push_token(&mut self, token: String) {
        self.send(Intent::PushToken(token));
    }
}
