//! The open tabs and the page the window shows. A session opened from
//! Home, from a link or by a send gets a tab; closing the open tab moves to
//! its neighbour, or Home when it was the last. A new session has no tab
//! until its first send starts it. A closed tab is kept (`closed_tabs`) so
//! it can be reopened. Core's route has no Home, so the page is
//! the host's.

use systemprompt_engine::run::RunStatus;
use systemprompt_engine::store::SessionId;
use systemprompt_ui_views::frame::TabEntry;

use super::LiveApp;

/// What the window shows under the tab strip: Home, a session (the open
/// one, or a new empty session), or a destination by its id.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Page {
    Home,
    #[default]
    Session,
    Destination(String),
}

impl LiveApp {
    pub(super) fn open_tab(&mut self, id: &SessionId) {
        if !self.tabs.contains(id) {
            self.tabs.push(id.clone());
        }
    }

    pub(super) fn close_tab(&mut self, id: &SessionId) {
        let Some(at) = self.tabs.iter().position(|t| t == id) else {
            return;
        };
        self.tabs.remove(at);
        self.closed_tabs.push(id.clone());
        if self.current() != Some(id) {
            return;
        }
        // Why: the tab that slides into the closed one's place, else the one
        // before it, as a browser does; with none left, Home.
        let next = self.tabs.get(at).or_else(|| self.tabs.last()).cloned();
        match next {
            Some(next) => self.select(next),
            None => {
                self.stash_draft();
                self.open = None;
                self.reset_talk();
                self.take_draft();
                self.page = Page::Home;
            },
        }
    }

    // Why: Close others keeps the tab it was asked from and opens it, as the
    // one left.
    pub(super) fn close_other_tabs(&mut self, id: &SessionId) {
        if !self.tabs.contains(id) {
            return;
        }
        let closed: Vec<SessionId> = self.tabs.iter().filter(|t| *t != id).cloned().collect();
        for other in closed {
            self.closed_tabs.push(other);
        }
        self.tabs.retain(|t| t == id);
        if self.current() != Some(id) || self.page != Page::Session {
            self.select(id.clone());
        }
    }

    // Why: Ctrl+Tab and Ctrl+Shift+Tab step through the tabs and wrap; from
    // Home or a new session they start at the first or the last.
    pub(super) fn step_tab(&mut self, forward: bool) {
        let n = self.tabs.len();
        if n == 0 {
            return;
        }
        let at = self
            .current()
            .filter(|_| self.page == Page::Session)
            .and_then(|id| self.tabs.iter().position(|t| t == id));
        let next = match (at, forward) {
            (Some(i), true) => (i + 1) % n,
            (Some(i), false) => (i + n - 1) % n,
            (None, true) => 0,
            (None, false) => n - 1,
        };
        if let Some(id) = self.tabs.get(next).cloned() {
            self.select(id);
        }
    }

    // Why: the strip's tabs as the views draw them: the saved title, the
    // project's name for the badge and whether a run is going.
    #[must_use]
    pub fn tab_entries(&self, project: Option<&str>) -> Vec<TabEntry> {
        self.tabs
            .iter()
            .map(|id| TabEntry {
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
            })
            .collect()
    }
}
