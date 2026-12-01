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

// Why: the live window offers each message's actions (Copy).
pub(super) fn fresh_transcript() -> TranscriptState {
    TranscriptState {
        message_actions: true,
        ..TranscriptState::default()
    }
}

impl LiveApp {
    pub(super) fn select(&mut self, id: SessionId) {
        self.open_tab(&id);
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

    // Why: Escape on a destination's page goes back where the person came
    // from: the open session, else Home. False when no destination shows or
    // the page has a fact, a preview or a notice open, which Escape closes
    // first, so the key goes on to whatever else takes it.
    pub(super) fn leave_destination(&mut self) -> bool {
        let holds_detail = self.brain.detail.is_some()
            || self.drive.open.is_some()
            || self.notices.opening.is_some();
        if holds_detail || !matches!(self.page, Page::Destination(_)) {
            return false;
        }
        self.page = if self.open.is_some() {
            Page::Session
        } else {
            Page::Home
        };
        true
    }

    pub(super) fn reset_talk(&mut self) {
        self.transcript = fresh_transcript();
        self.dock = DockState::default();
        self.docked.clear();
        self.answering.clear();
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
            unread: self.notices.unread(),
        }
    }

    pub(super) fn set_sidebar(&mut self, open: bool) {
        self.window.sidebar.open = open;
        if open {
            self.drawer.open();
        } else {
            self.drawer.close();
        }
    }
}
