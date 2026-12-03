//! Signing out, from Settings' account section, the gate and the palette:
//!
//! the harness client ends the session for the active account, and once it has,
//! what belonged to that account is cleared from the window, which the accounts
//! feed then returns to the sign-in gate.

use systemprompt_harness::client::screen::sidebar::SessionList;
use systemprompt_ui_views::settings::SettingsSection;

use super::error::LiveError;
use super::toasts::{SIGN_OUT_FAILED, ToastSubject};
use super::{LiveApp, Page};

impl LiveApp {
    pub(super) fn signed_out(&mut self, result: Result<(), LiveError>) {
        match result {
            Ok(()) => {
                self.settings.failure = None;
                self.forget_account();
            },
            // Why: the cause is drawn in Settings' account section; asked
            // for from anywhere else, a toast says so and opens it.
            Err(cause) => {
                let cause = cause.to_string();
                if !self.settings_open() {
                    let subject = ToastSubject::Settings(SettingsSection::Account);
                    self.toast_failure(SIGN_OUT_FAILED, cause.clone(), Some(subject));
                }
                self.settings.failure = Some(cause);
            },
        }
    }

    pub(super) fn sign_out(&mut self) {
        if let Some(id) = self.accounts.active.clone() {
            self.settings.failure = None;
            self.push(super::Effect::SignOut(id));
        }
    }

    // Why: the sessions, the models and the open conversation were read
    // with the account's credentials; none of it stays on screen once it
    // has gone. The project, the drafts and the window's own choices stay.
    fn forget_account(&mut self) {
        self.stash_draft();
        self.open = None;
        self.page = Page::Home;
        self.reset_talk();
        self.take_draft();
        self.sessions = SessionList::default();
        self.statuses.clear();
        self.expanded.clear();
        self.opened.retain(|_| false);
        self.models.clear();
        self.models_loaded = false;
        self.palette.close();
        // Why: discard-ok: the window is going back to the gate, so focus
        // returns to no opener.
        let _opener = self.picker.close();
        self.live = false;
        super::members::messages::forget(self);
    }
}
