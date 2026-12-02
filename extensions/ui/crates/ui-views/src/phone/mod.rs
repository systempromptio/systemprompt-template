//! The phone shell: the shared frame at the phone's size, with its drawer as
//! the one navigation surface, a route stack over home, system Back, and the
//! window's insets (status bar, navigation bar, keyboard) kept clear of the
//! content. Destinations are the modules in [`destinations::ALL`] whose
//! feature the instance admits; with none, the shell is the frame alone.
//!
//! Nothing here moves on its own. The drawer is the frame's; a pushed page
//! replaces the one under it in place, with no flight, no drag and no
//! transition of the shell's own. Android hands Back to Rune as Escape: an
//! open drawer takes it first (the kit's modal), then [`on_key`] pops the
//! stack, and at home the key goes unhandled so the system leaves the app.

pub mod approvals;
mod approvals_answers;
mod approvals_card;
mod approvals_model;
#[cfg(test)]
mod approvals_tests;
mod bind;
pub mod chat;
pub mod chat_flow;
mod chat_model;
mod chat_page;
#[cfg(test)]
mod chat_tests;
mod danger;
pub mod destinations;
mod fold_draft;
mod fold_store;
mod fold_times;
pub mod gate;
mod gate_intents;
#[cfg(test)]
mod gate_tests;
pub mod home;
pub mod inbox;
mod inbox_flow;
#[cfg(test)]
mod inbox_tests;
pub mod phase;
mod platform;
pub mod registry;
pub mod runs;
pub mod runs_flow;
mod runs_model;
mod runs_page;
pub mod schedules;
pub mod sessions;
mod sessions_filter;
mod stack;
#[cfg(test)]
mod tests;
pub mod touch;
pub mod transcript_fold;
#[cfg(test)]
mod transcript_fold_tests;
mod view;

pub use bind::{PhoneSession, instance_name, session, sync_line};
pub use chat_page::attach;
pub use destinations::{Destination, Slots};
pub use gate_intents::{SignInAsk, camera_refused, cleartext_refused, library_path, scanned};
pub use platform::{Dictation, DictationStop, HostAction, Platform, PushPermission};
pub use stack::{Route, RouteStack};
pub use view::view;

use std::collections::BTreeMap;

use systemprompt_screens::governance::Fix;
use systemprompt_ui_components::drawer::DrawerState;
use systemprompt_ui_components::theme::rune::{Key, KeyEvent, TextEdit, Tx};

use crate::frame::FrameIntent;
use crate::frame::work::{ColumnDrag, WorkIntent};

/// The shell's state: where it is, what the session admits, what the
/// destinations read, and what it has asked the host to do.
/// `reduced_motion` is the device's setting as the host reports it.
#[derive(Debug, Default)]
pub struct PhoneShell {
    pub stack: RouteStack,
    pub drawer: DrawerState,
    pub columns: ColumnDrag,
    pub session: PhoneSession,
    pub slots: Slots,
    pub platform: Platform,
    pub pending: Option<Route>,
    pub reduced_motion: Option<bool>,
    /// Text a destination's page holds while it is typed, by the page's key.
    pub drafts: BTreeMap<&'static str, TextEdit>,
    pub gate: gate::Gate,
    pub home: home::HomeState,
    pub chat: chat::ChatState,
    pub runs: runs::RunsState,
    outbox: Vec<HostAction>,
}

impl PhoneShell {
    pub fn ask(&mut self, action: HostAction) {
        self.outbox.push(action);
    }

    /// What the shell has asked since the last call, oldest first.
    pub fn take_actions(&mut self) -> Vec<HostAction> {
        std::mem::take(&mut self.outbox)
    }

    /// Opens `route` (a notification's) once its destination is admitted;
    /// until then it waits in `pending`, and signing out drops it.
    pub fn open(&mut self, route: Route) {
        if destinations::find(&self.session.admitted, &route.destination).is_some() {
            self.stack.open(route);
            self.drawer.close();
            self.pending = None;
        } else {
            self.pending = Some(route);
        }
    }

    pub fn set_session(&mut self, session: PhoneSession) {
        self.session = session;
        if !self.session.signed_in {
            self.stack.home();
            self.slots.clear();
            self.drafts.clear();
            self.home = home::HomeState::default();
            self.chat = chat::ChatState::default();
            self.runs = runs::RunsState::default();
            self.pending = None;
            return;
        }
        // Why: a destination the instance stopped admitting is closed, and
        // the person is back home rather than on a page nothing feeds.
        let open = self.stack.destination().map(str::to_owned);
        if open.is_some_and(|id| destinations::find(&self.session.admitted, &id).is_none()) {
            self.stack.home();
        }
        if let Some(route) = self.pending.take() {
            self.open(route);
        }
    }
}

pub fn apply(shell: &mut PhoneShell, intent: FrameIntent) {
    match intent {
        FrameIntent::Work(WorkIntent::ToggleSidebar) => shell.drawer.toggle(),
        // Why: the status dot is all the compact bar shows of the sync; the
        // drawer's account line carries its words and its fix.
        FrameIntent::ShowStatus => shell.drawer.open(),
        FrameIntent::NewSession => {
            shell.stack.home();
            shell.drawer.close();
        },
        FrameIntent::OpenDestination(id) => {
            if destinations::find(&shell.session.admitted, &id).is_some() {
                shell.stack.open(Route::root(id));
                shell.drawer.close();
            }
        },
        FrameIntent::FixSync(fix) => shell.ask(HostAction::Fix(match fix {
            Fix::Wait => Fix::SyncNow,
            other => other,
        })),
        FrameIntent::SelectSession(id) => sessions::select(shell, &id),
        FrameIntent::RetrySessions => sessions::retry(shell),
        // Why: the phone has no project, palette or working pane, no search
        // over its sessions, no subagent rows and no instance page, so these
        // name nothing to open here.
        FrameIntent::Work(_)
        | FrameIntent::OpenProjectSwitcher
        | FrameIntent::OpenInstance
        | FrameIntent::OpenPalette
        | FrameIntent::ClearSearch
        | FrameIntent::ToggleExpanded(_)
        | FrameIntent::OpenHome
        | FrameIntent::SelectTab(_)
        | FrameIntent::CloseTab(_)
        | FrameIntent::NextTab
        | FrameIntent::PreviousTab
        | FrameIntent::SignOut
        | FrameIntent::CloseOtherTabs(_)
        | FrameIntent::SessionAction(..)
        | FrameIntent::ConfirmDelete
        | FrameIntent::CancelDelete
        | FrameIntent::OpenChange(_)
        | FrameIntent::CloseChange
        | FrameIntent::ExpandFold(_)
        | FrameIntent::ConfirmRevert
        | FrameIntent::CancelRevert
        | FrameIntent::Unrevert
        | FrameIntent::ConfirmRename
        | FrameIntent::CancelRename
        | FrameIntent::GoBack
        | FrameIntent::GoForward
        | FrameIntent::PrevSession
        | FrameIntent::NextSession
        | FrameIntent::PrevUnseen
        | FrameIntent::NextUnseen
        | FrameIntent::SearchSessions
        | FrameIntent::ReopenClosedTab
        | FrameIntent::ToggleFullscreen
        | FrameIntent::About
        | FrameIntent::ExportLogs
        | FrameIntent::Quit
        | FrameIntent::ZoomIn
        | FrameIntent::ZoomOut
        | FrameIntent::ZoomReset
        | FrameIntent::CheckForUpdates
        | FrameIntent::UpdateDownload
        | FrameIntent::UpdateCancel
        | FrameIntent::UpdateRestart
        | FrameIntent::UpdateLater
        | FrameIntent::ShowReleaseNotes
        | FrameIntent::SelectLayer(_) => {},
    }
}

/// System Back, as Escape: pops one route; at home it is left unhandled.
pub fn on_key(shell: &mut PhoneShell, ev: &KeyEvent, _tx: &mut Tx) -> bool {
    ev.key == Key::Escape && shell.stack.pop()
}
