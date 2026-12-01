//! The session menu's actions, carried through the engine: compact a
//! session's history, and delete a session, which waits for the person's
//! confirmation first. A deleted session leaves the list, its tab, its draft
//! and the window if it was open. A failure on the open session is named in
//! the composer; one on another session is a toast that opens it.
//!
//! The views offer no session menu yet, so nothing presses these; the
//! request for its intents is in the lane report.

use systemprompt_engine::store::SessionId;

use super::{Effect, LiveApp, Page};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionAction {
    Compact,
    Delete,
}

impl LiveApp {
    pub fn session_action(&mut self, id: SessionId, action: SessionAction) {
        match action {
            SessionAction::Compact => self.push(Effect::Compact(id)),
            // Why: deleting cannot be undone, so it only asks; the effect goes
            // out from `confirm_delete`.
            SessionAction::Delete => self.confirm_delete = Some(id),
        }
    }

    pub fn confirm_delete(&mut self) {
        if let Some(id) = self.confirm_delete.take() {
            self.push(Effect::Delete(id));
        }
    }

    pub fn cancel_delete(&mut self) {
        self.confirm_delete = None;
    }

    pub(super) fn compacted(&mut self, id: &SessionId, result: Result<(), String>) {
        if let Err(cause) = result {
            self.session_failed(id, super::toasts::COMPACT_FAILED, cause);
        }
    }

    pub(super) fn deleted(&mut self, id: &SessionId, result: Result<bool, String>) {
        match result {
            Ok(_) => self.forget_session(id),
            Err(cause) => self.session_failed(id, super::toasts::DELETE_FAILED, cause),
        }
    }

    // Why: `Ok(false)` (the store had no such session) is gone all the same.
    fn forget_session(&mut self, id: &SessionId) {
        self.sessions.remove(id);
        self.statuses.remove(id);
        self.expanded.remove(id);
        self.close_tab(id);
        if self.current() == Some(id) {
            self.open = None;
            self.reset_talk();
            self.take_draft();
            self.page = Page::Home;
        }
        // Why: last, as moving off the session stashed its draft.
        self.drafts.forget(id);
    }

    fn session_failed(&mut self, id: &SessionId, title: &str, cause: String) {
        if self.current() == Some(id) {
            self.composer.failed(cause);
        } else {
            tracing::warn!(%cause, "a session menu action failed on a session that is not open");
            let subject = super::toasts::ToastSubject::Session(id.clone());
            self.toast_failure(title, cause, Some(subject));
        }
    }
}
