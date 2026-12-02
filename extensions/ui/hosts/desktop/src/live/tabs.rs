//! The open sessions and the page the centre shows.
//!
//! A session opened from the sidebar, Home, a link or a send joins the open
//! sessions the sidebar lists at its head (`OpenSessions`, the frame's model);
//! closing the one in view moves to its neighbour, or Home when it was the
//! last. A new session is not listed until its first send starts it. Core's
//! route has no Home, so the page is the host's.

use systemprompt_engine::run::RunStatus;
use systemprompt_engine::store::SessionId;
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::frame::{Landing, OpenSession};

use super::LiveApp;

/// What the centre shows: Home, a session (the open one, or a new empty
/// session), a section's own view, or Settings by its destination id, a
/// whole page beside the sidebar.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Page {
    Home,
    #[default]
    Session,
    Section(DestinationView),
    Destination(String),
}

impl LiveApp {
    fn land(&mut self, landing: Landing) {
        match landing {
            Landing::Stay => {},
            Landing::Session(id) => self.select(id),
            Landing::Home => {
                self.stash_draft();
                self.open = None;
                self.reset_talk();
                self.take_draft();
                self.page = Page::Home;
            },
        }
    }

    fn shown(&self) -> Option<&SessionId> {
        self.current().filter(|_| self.page == Page::Session)
    }

    pub(super) fn close_session(&mut self, id: &SessionId) {
        let current = self.current().cloned();
        let landing = self.opened.close(id, current.as_ref());
        self.land(landing);
    }

    pub(super) fn close_other_sessions(&mut self, id: &SessionId) {
        let landing = self.opened.close_others(id);
        self.land(landing);
    }

    pub(super) fn step_open(&mut self, forward: bool) {
        let landing = self.opened.step(self.shown(), forward);
        self.land(landing);
    }

    pub(super) fn reopen_closed(&mut self) {
        let sessions = &self.sessions;
        let landing = self.opened.reopen(|id| sessions.contains(id));
        self.land(landing);
    }

    #[must_use]
    pub const fn can_reopen(&self) -> bool {
        self.opened.can_reopen()
    }

    // Why: the open sessions as the sidebar draws them: the saved title, the
    // project's name for the badge, whether a run is going and whether it is
    // the session in view.
    #[must_use]
    pub fn open_sessions(&self, project: Option<&str>) -> Vec<OpenSession> {
        let shown = self.shown();
        self.opened
            .ids()
            .iter()
            .map(|id| OpenSession {
                id: id.clone(),
                title: self
                    .sessions
                    .get(id)
                    .map(|s| s.title.clone())
                    .filter(|t| !t.trim().is_empty()),
                project: project.map(str::to_owned),
                busy: matches!(
                    self.statuses.get(id),
                    Some(RunStatus::Busy | RunStatus::Retry { .. })
                ),
                selected: shown == Some(id),
            })
            .collect()
    }
}
