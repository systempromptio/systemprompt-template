//! The open sessions the sidebar lists at its head, in the order Ctrl+Tab
//! walks them, and those closed lately, most recent last, for Reopen. A
//! reduction returns where the view goes; the host shows it.

use systemprompt_models::session::SessionId;

const CLOSED_CAP: usize = 20;

/// Where the view goes after a close or a step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Landing {
    Stay,
    Session(SessionId),
    Home,
}

/// The open sessions and the closed ones, as plain data both hosts reduce.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpenSessions {
    open: Vec<SessionId>,
    closed: Vec<SessionId>,
}

impl OpenSessions {
    #[must_use]
    pub fn ids(&self) -> &[SessionId] {
        &self.open
    }

    #[must_use]
    pub fn contains(&self, id: &SessionId) -> bool {
        self.open.contains(id)
    }

    #[must_use]
    pub const fn can_reopen(&self) -> bool {
        !self.closed.is_empty()
    }

    #[must_use]
    pub const fn closed_len(&self) -> usize {
        self.closed.len()
    }

    pub fn select(&mut self, id: &SessionId) {
        if !self.open.contains(id) {
            self.open.push(id.clone());
        }
    }

    pub fn retain(&mut self, keep: impl Fn(&SessionId) -> bool) {
        self.open.retain(|id| keep(id));
    }

    fn record_closed(&mut self, id: SessionId) {
        self.closed.retain(|c| c != &id);
        self.closed.push(id);
        if self.closed.len() > CLOSED_CAP {
            self.closed.remove(0);
        }
    }

    // Why: the session that slides into the closed one's place, else the one
    // before it, as a browser does; with none left, Home.
    pub fn close(&mut self, id: &SessionId, current: Option<&SessionId>) -> Landing {
        let Some(at) = self.open.iter().position(|o| o == id) else {
            return Landing::Stay;
        };
        self.open.remove(at);
        self.record_closed(id.clone());
        if current != Some(id) {
            return Landing::Stay;
        }
        self.open
            .get(at)
            .or_else(|| self.open.last())
            .cloned()
            .map_or(Landing::Home, Landing::Session)
    }

    // Why: Close others keeps the session it was asked from and shows it, as
    // the one left.
    pub fn close_others(&mut self, id: &SessionId) -> Landing {
        if !self.open.contains(id) {
            return Landing::Stay;
        }
        let others: Vec<SessionId> = self.open.iter().filter(|o| *o != id).cloned().collect();
        for other in others {
            self.record_closed(other);
        }
        self.open.retain(|o| o == id);
        Landing::Session(id.clone())
    }

    // Why: one step through the open list, wrapping at either end; from Home
    // or a new session the first step lands on the first or the last.
    #[must_use]
    pub fn step(&self, shown: Option<&SessionId>, forward: bool) -> Landing {
        let n = self.open.len();
        if n == 0 {
            return Landing::Stay;
        }
        let at = shown.and_then(|c| self.open.iter().position(|o| o == c));
        let next = match (at, forward) {
            (Some(i), true) => (i + 1) % n,
            (Some(i), false) => (i + n - 1) % n,
            (None, true) => 0,
            (None, false) => n - 1,
        };
        Landing::Session(self.open[next].clone())
    }

    // Why: the most recent closed one `exists` admits and is not open again;
    // those it refuses are dropped on the way.
    pub fn reopen(&mut self, exists: impl Fn(&SessionId) -> bool) -> Landing {
        while let Some(id) = self.closed.pop() {
            if exists(&id) && !self.open.contains(&id) {
                return Landing::Session(id);
            }
        }
        Landing::Stay
    }
}

impl FromIterator<SessionId> for OpenSessions {
    fn from_iter<I: IntoIterator<Item = SessionId>>(ids: I) -> Self {
        let mut opened = Self::default();
        for id in ids {
            opened.select(&id);
        }
        opened
    }
}
