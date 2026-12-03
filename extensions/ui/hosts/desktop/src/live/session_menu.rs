//! The session menu's actions, carried through the engine: rename a session
//! (`edits`), compact its history, and delete a session, which waits for the
//! person's confirmation first.
//!
//! A deleted session leaves the list, its tab, its draft and the window if it
//! was open. A failure on the open session is named in the composer; one on
//! another session is a toast that opens it. The menu is the views' (a Home
//! row, the session header, an open session's row in the sidebar); which one is
//! open is `session_menu`, and the confirmation is drawn from `confirm_delete`
//! by [`delete_confirmation`].

use systemprompt_engine::store::SessionId;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::El;
use systemprompt_ui_views::frame::{OpenMenu, SessionMenu, SessionMenuAction, delete_dialog_in};

use super::error::LiveError;
use super::{Effect, LiveApp, Page, intents};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionAction {
    Rename,
    Compact,
    Delete,
}

impl From<SessionMenuAction> for SessionAction {
    fn from(action: SessionMenuAction) -> Self {
        match action {
            SessionMenuAction::Rename => Self::Rename,
            SessionMenuAction::Compact => Self::Compact,
            SessionMenuAction::Delete => Self::Delete,
        }
    }
}

const fn menu_slot(app: &mut LiveApp) -> &mut Option<String> {
    &mut app.session_menu
}

// Why: the one lens every session menu in the window shares, so one opens
// at a time.
#[must_use]
pub fn menu_lens(app: &LiveApp) -> SessionMenu<'_, LiveApp> {
    SessionMenu {
        open: app.session_menu.as_deref(),
        access: menu_slot,
    }
}

// Why: the open sessions' menus in the sidebar, on the same lens.
#[must_use]
pub fn open_menu(app: &LiveApp) -> OpenMenu<LiveApp> {
    OpenMenu {
        open: app.session_menu.clone(),
        access: menu_slot,
    }
}

// Why: the confirmation names the session as the list holds it.
pub fn delete_confirmation(app: &LiveApp, t: &Tokens, layer: &mut Vec<El>) {
    let title = app
        .confirm_delete
        .as_ref()
        .and_then(|id| app.sessions.get(id))
        .map(|s| s.title.as_str());
    delete_dialog_in(
        t,
        (app.confirm_delete.is_some(), title),
        intents::frame,
        layer,
        app.locale,
    );
}

impl LiveApp {
    pub fn session_action(&mut self, id: SessionId, action: SessionAction) {
        match action {
            SessionAction::Rename => self.start_rename(id),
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

    pub(super) fn compacted(&mut self, id: &SessionId, result: Result<(), LiveError>) {
        if let Err(cause) = result {
            self.session_failed(id, super::toasts::COMPACT_FAILED, cause.to_string());
        }
    }

    pub(super) fn deleted(&mut self, id: &SessionId, result: Result<bool, LiveError>) {
        match result {
            Ok(_) => self.forget_session(id),
            Err(cause) => self.session_failed(id, super::toasts::DELETE_FAILED, cause.to_string()),
        }
    }

    // Why: `Ok(false)` (the store had no such session) is gone all the same.
    fn forget_session(&mut self, id: &SessionId) {
        self.sessions.remove(id);
        self.statuses.remove(id);
        self.expanded.remove(id);
        self.close_session(id);
        if self.current() == Some(id) {
            self.open = None;
            self.reset_talk();
            self.take_draft();
            self.page = Page::Home;
        }
        // Why: last, as moving off the session stashed its draft.
        self.drafts.forget(id);
    }

    pub(super) fn session_failed(
        &mut self,
        id: &SessionId,
        title: super::toasts::words::HostWords,
        cause: String,
    ) {
        if self.current() == Some(id) {
            self.composer.failed(cause);
        } else {
            tracing::warn!(%cause, "a session menu action failed on a session that is not open");
            let subject = super::toasts::ToastSubject::Session(id.clone());
            self.toast_failure(title, cause, Some(subject));
        }
    }
}
