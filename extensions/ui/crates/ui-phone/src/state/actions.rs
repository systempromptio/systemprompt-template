//! What a press does: the local change at once (a push, the drawer, a
//! confirm step, a haptic) and the intent queued for the client.

use systemprompt_identifiers::{CallId, ContextId};
use systemprompt_ui_components::theme::rune::TextEdit;

use super::{Intent, PhoneState};
use crate::model::{SessionRow, ThemeWord};
use crate::platform::HapticKind;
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
        if self.confirm_widening.take().is_some() {
            return true;
        }
        if self.confirm_cancel {
            self.confirm_cancel = false;
            return true;
        }
        if self.confirm_sign_out {
            self.confirm_sign_out = false;
            return true;
        }
        let leaving = self.routes.top().clone();
        if !self.routes.back() {
            return false;
        }
        match leaving {
            Screen::Approval(_) => self.send(Intent::CloseApproval),
            Screen::Run(_) => self.send(Intent::CloseRun),
            _ => {},
        }
        true
    }

    pub const fn toggle_drawer(&mut self) {
        self.drawer.toggle();
    }

    // Why: chooses a destination: the stack starts again from it.
    pub fn go(&mut self, destination: Destination) {
        let screen = destination.screen();
        self.routes.reset(screen.clone());
        self.drawer.close();
        self.confirm_sign_out = false;
        self.send(Intent::Refresh(screen));
    }

    pub fn go_home(&mut self) {
        self.routes.reset(Screen::Home);
        self.drawer.close();
    }

    pub fn new_chat(&mut self) {
        self.chat.open = false;
        self.chat.session = None;
        self.chat.tools_open.clear();
        self.routes.reset(Screen::Chat);
        self.drawer.close();
    }

    pub fn open_session(&mut self, row: &SessionRow) {
        self.drawer.close();
        if row.run {
            self.routes.reset(Screen::Runs);
            self.open_run(row.id.clone());
        } else {
            self.routes.reset(Screen::Chat);
            self.chat.session = Some(row.id.clone());
            self.chat.tools_open.clear();
            self.send(Intent::OpenChat(row.id.clone()));
        }
    }

    pub fn open_approval(&mut self, id: CallId) {
        self.confirm_widening = None;
        self.routes.push(Screen::Approval(id.clone()));
        self.send(Intent::OpenApproval(id));
    }

    // Why: allow or deny. An allow that widens the sandbox asks once more, with
    // the root it grants named, before it is sent (two actions, X12).
    pub fn decide(&mut self, id: CallId, allow: bool) {
        let widens = self
            .approvals
            .pending_row(&id)
            .is_some_and(|row| row.widening.is_some());
        if allow && widens && self.confirm_widening.as_ref() != Some(&id) {
            self.confirm_widening = Some(id);
            self.platform.haptic(HapticKind::Snap);
            return;
        }
        self.confirm_widening = None;
        self.platform.haptic(if allow {
            HapticKind::Commit
        } else {
            HapticKind::Deny
        });
        self.send(Intent::Decide { id, allow });
    }

    pub fn allow_for_session(&mut self, id: CallId) {
        self.platform.haptic(HapticKind::Commit);
        self.send(Intent::AllowForSession(id));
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

    pub fn start_chat(&mut self, agent: String) {
        self.chat.session = None;
        self.chat.tools_open.clear();
        self.routes.reset(Screen::Chat);
        self.send(Intent::StartChat(agent));
    }

    // Why: sends the composer's text; the draft stays until the instance has
    // taken it, so a failed send keeps it.
    pub fn chat_send(&mut self) {
        if let Some(text) = take_text(&mut self.composer) {
            self.end_dictation();
            self.platform.haptic(HapticKind::Commit);
            self.send(Intent::ChatSend(text));
        }
    }

    // Why: home's composer: the first send starts a conversation with the
    // first agent and moves to it.
    pub fn home_send(&mut self) {
        let Some(agent) = self.chat.agents.first().cloned() else {
            return;
        };
        let Some(text) = take_text(&mut self.composer) else {
            return;
        };
        self.end_dictation();
        self.platform.haptic(HapticKind::Commit);
        self.start_chat(agent);
        self.send(Intent::ChatSend(text));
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

    pub fn open_document(&mut self, id: String) {
        self.routes.push(Screen::Document(id.clone()));
        self.send(Intent::OpenDocument(id));
    }

    // Why: posts the comment; a refused one keeps its draft.
    pub fn post_comment(&mut self) {
        if let Some(body) = take_text(&mut self.comment) {
            self.send(Intent::Comment(body));
        }
    }

    // Why: sign out asks once, as cancel does; the second press sends it.
    pub fn sign_out(&mut self) {
        if self.confirm_sign_out {
            self.confirm_sign_out = false;
            self.send(Intent::SignOut);
        } else {
            self.confirm_sign_out = true;
            self.platform.haptic(HapticKind::Snap);
        }
    }

    pub fn set_theme(&mut self, theme: ThemeWord) {
        self.send(Intent::SetTheme(theme));
    }

    pub fn open_notification(&mut self, id: String) {
        self.send(Intent::MarkRead(id));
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
