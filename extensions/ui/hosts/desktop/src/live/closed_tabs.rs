//! The tabs closed lately, most recent last, so Reopen closed tab brings
//! back the last one that still names a session.

use systemprompt_engine::store::SessionId;

use super::LiveApp;

// Why: as many as a browser's recently closed list offers.
pub const CAP: usize = 20;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClosedTabs {
    stack: Vec<SessionId>,
}

impl ClosedTabs {
    // Why: a tab closed twice is reopened from its latest place only.
    pub fn push(&mut self, id: SessionId) {
        self.stack.retain(|t| t != &id);
        self.stack.push(id);
        if self.stack.len() > CAP {
            self.stack.remove(0);
        }
    }

    // Why: the most recent one `exists` admits; those it refuses (a
    // session deleted since, a tab open again) are dropped on the way.
    pub fn pop(&mut self, exists: impl Fn(&SessionId) -> bool) -> Option<SessionId> {
        while let Some(id) = self.stack.pop() {
            if exists(&id) {
                return Some(id);
            }
        }
        None
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.stack.is_empty()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.stack.len()
    }
}

impl LiveApp {
    // Why: whether the app menu lists Reopen closed tab.
    #[must_use]
    pub fn can_reopen_tab(&self) -> bool {
        !self.closed_tabs.is_empty()
    }

    pub(super) fn reopen_closed_tab(&mut self) {
        let (sessions, tabs) = (&self.sessions, &self.tabs);
        let found = self
            .closed_tabs
            .pop(|id| sessions.contains(id) && !tabs.contains(id));
        if let Some(id) = found {
            self.select(id);
        }
    }
}
