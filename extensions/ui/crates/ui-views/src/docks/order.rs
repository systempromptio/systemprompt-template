//! The one order of the requests that hold the composer's place, and the
//! parts of the state that move through it: a sign-in that has expired
//! first, then the review of a reverted session, approvals, questions, the
//! connection being out of reach, and a failed send; oldest first within a
//! rank. Approvals and questions outrank the connection so they stay
//! answerable offline, where the answer waits for the connection. The person
//! can step through the queue without reordering it, and raise or lower the
//! Compact sheet.

use super::request_notice::{DockNotice, NoticeKind};
use super::{DockRequest, DockState};

/// A request's place in the order; lower holds the composer first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rank {
    SignInExpired,
    Review,
    Approval,
    Question,
    Offline,
    SendFailed,
}

impl Rank {
    #[must_use]
    pub const fn of(request: &DockRequest) -> Self {
        match request {
            DockRequest::Approval(_) => Self::Approval,
            DockRequest::Question(_) => Self::Question,
            DockRequest::Review(_) => Self::Review,
            DockRequest::Notice(DockNotice::SignInExpired { .. }) => Self::SignInExpired,
            DockRequest::Notice(DockNotice::Offline { .. }) => Self::Offline,
            DockRequest::Notice(DockNotice::SendFailed(_)) => Self::SendFailed,
        }
    }

    #[must_use]
    pub const fn of_notice(kind: NoticeKind) -> Self {
        match kind {
            NoticeKind::SignInExpired => Self::SignInExpired,
            NoticeKind::Offline => Self::Offline,
            NoticeKind::SendFailed => Self::SendFailed,
        }
    }
}

impl DockState {
    // Why: the one sort. A request goes after every request of its rank or
    // a higher one, so the list stays ranked and oldest first within a rank.
    pub(super) fn insert_ranked(&mut self, request: DockRequest) {
        let rank = request.rank();
        let at = self
            .requests
            .iter()
            .position(|r| r.rank() > rank)
            .unwrap_or(self.requests.len());
        self.requests.insert(at, request);
    }

    // Why: the head is the request the person stepped to, while it waits;
    // otherwise the first in the order.
    pub(super) fn head_at(&self) -> Option<usize> {
        self.shown
            .as_deref()
            .and_then(|id| self.requests.iter().position(|r| r.id() == id))
            .or_else(|| (!self.requests.is_empty()).then_some(0))
    }

    // Why: Next and Previous step through the queue and wrap; nothing is
    // reordered, so the order stays the one sort.
    pub(super) fn step(&mut self, forward: bool) -> bool {
        let (Some(at), len) = (self.head_at(), self.requests.len()) else {
            return false;
        };
        if len < 2 {
            return false;
        }
        let next = if forward {
            (at + 1) % len
        } else {
            (at + len - 1) % len
        };
        self.show(next)
    }

    pub(super) fn bring_forward(&mut self, id: &str) -> bool {
        match self.requests.iter().position(|r| r.id() == id) {
            Some(at) if Some(at) != self.head_at() => self.show(at),
            _ => false,
        }
    }

    fn show(&mut self, at: usize) -> bool {
        let Some(id) = self.requests.get(at).map(|r| r.id().to_owned()) else {
            return false;
        };
        self.shown = (at != 0).then_some(id);
        self.arrived = None;
        self.expanded = false;
        self.sheet.open();
        true
    }

    pub(super) const fn set_sheet(&mut self, open: bool) -> bool {
        if self.sheet.is_open() == open {
            return false;
        }
        if open {
            self.sheet.open();
        } else {
            self.sheet.close();
        }
        true
    }

    // Why: the Compact sheet is lowered to its grabber; a request still
    // waits, so the person can raise it again.
    #[must_use]
    pub const fn is_lowered(&self) -> bool {
        !self.sheet.is_open() && !self.sheet.is_dragging()
    }
}
