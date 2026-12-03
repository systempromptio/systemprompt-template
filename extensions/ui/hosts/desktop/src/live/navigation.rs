//! Where the window is: the session it opens, the page it shows, the
//! sidebar's state and the model it sends to, each set on the live state.

use systemprompt_engine::run::RunStatus;
use systemprompt_engine::store::SessionId;
use systemprompt_ui_views::composer::ComposerState;
use systemprompt_ui_views::docks::DockState;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::TranscriptState;

use super::{Effect, LiveApp, OpenSession, Page};
use crate::platform::TrayStatus;

const RECENT_MODELS: usize = 5;

// Why: the live window offers each message's actions (Copy) and resends a
// failed reply's prompt on Retry.
pub(super) fn fresh_transcript() -> TranscriptState {
    TranscriptState {
        message_actions: true,
        retry: true,
        ..TranscriptState::default()
    }
}

impl LiveApp {
    #[must_use]
    pub fn current(&self) -> Option<&SessionId> {
        self.open.as_ref().map(|open| &open.id)
    }

    #[must_use]
    pub const fn sidebar_open(&self) -> bool {
        self.window.sidebar.open
    }

    pub(super) fn select(&mut self, id: SessionId) {
        self.opened.select(&id);
        self.page = Page::Session;
        if self.current() == Some(&id) {
            return;
        }
        self.stash_draft();
        let mut open = OpenSession::new(id.clone());
        open.reading = true;
        self.open = Some(open);
        self.reset_talk();
        self.take_draft();
        self.push(Effect::Load(id));
        // Why: on a phone-narrow window the open session replaces the list.
        if self.drawer.is_open() && SizeClass::from_width(self.window.frame.width).is_compact() {
            self.drawer.close();
        }
    }

    pub(super) fn reset_talk(&mut self) {
        self.transcript = fresh_transcript();
        self.first_tokens.clear();
        self.dock = DockState::default();
        let draft = std::mem::take(&mut self.composer.draft);
        self.composer = ComposerState {
            draft,
            ..ComposerState::default()
        };
    }

    // Why: the account line (the instance, the sync in words and its fix)
    // is the drawer's foot on a phone-narrow window and Home's elsewhere.
    pub(super) fn show_account(&mut self) {
        if SizeClass::from_width(self.window.frame.width).is_compact() {
            self.set_sidebar(true);
        } else {
            self.page = Page::Home;
        }
    }

    // Why: the model sends go to, from the picker or Settings' default,
    // first among the recent ones.
    pub(super) fn choose_model(&mut self, id: String) {
        self.recent_models.retain(|r| r != &id);
        self.recent_models.insert(0, id.clone());
        self.recent_models.truncate(RECENT_MODELS);
        self.model = Some(id);
    }

    // Why: what the tray says is under way: the sessions the engine reports
    // running, the open session's approvals waiting, the unread notices.
    #[must_use]
    pub fn tray_status(&self) -> TrayStatus {
        TrayStatus {
            running: self
                .statuses
                .values()
                .filter(|status| !matches!(status, RunStatus::Idle))
                .count(),
            awaiting_approval: self
                .open
                .as_ref()
                .is_some_and(|o| !o.permissions.is_empty()),
            unread: self.notifications.unread(),
        }
    }

    pub(super) const fn set_sidebar(&mut self, open: bool) {
        self.window.sidebar.open = open;
        if open {
            self.drawer.open();
        } else {
            self.drawer.close();
        }
    }
}
