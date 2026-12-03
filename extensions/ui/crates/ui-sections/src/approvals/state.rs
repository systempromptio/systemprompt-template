//! Approvals as one window or one phone holds them.
//!
//! The queue last read, the request opened, the confirmation and the reason
//! stage of an answer being made, every answer on its way and the last one
//! refused.

use systemprompt_ui_components::locale::{Elapsed, Locale};
use systemprompt_ui_components::theme::rune::TextEdit;

use super::model::{
    ApprovalsModel, Lasting, QueueLoad, RecentApproval, RequestFace, RequestModel, WaitingApproval,
    WaitingRequest,
};
use super::port::Verdict;
use super::problem::ApprovalsProblem;
use crate::row::RowRef;

/// One answer on its way to the host, so its refusal finds what it answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ticket(u64);

/// An answer sent and not yet recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deciding {
    pub ticket: Ticket,
    pub call: RowRef,
    pub verdict: Verdict,
}

/// The feel of a moment, for a host that has haptics to play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApprovalFeel {
    Commit,
    Deny,
    // Why: an allow stopped to ask once more.
    Snap,
    Refused,
}

/// Where the host's read of the queue stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum QueueStanding {
    #[default]
    Connecting,
    Live,
    // Why: the last read failed; `since` is how long ago one answered.
    Failing {
        problem: ApprovalsProblem,
        since: Option<Elapsed>,
    },
}

/// The queue as the host last read it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Queue {
    pub waiting: Vec<WaitingApproval>,
    pub recent: Vec<RecentApproval>,
    pub standing: QueueStanding,
}

/// The Approvals section.
#[derive(Debug, Clone, Default)]
pub struct ApprovalsState {
    pub locale: Locale,
    // Why: `None` until the host's first read answers.
    pub queue: Option<Queue>,
    pub read_failed: Option<ApprovalsProblem>,
    // Why: how long this host's lasting allow holds, for its button's words.
    pub lasting: Lasting,
    pub opened: Option<RowRef>,
    // Why: the request whose allow widens the sandbox and waits to be
    // confirmed.
    pub confirm: Option<RowRef>,
    // Why: the request whose denial is taking a typed reason.
    pub reasoning: Option<RowRef>,
    pub reason: TextEdit,
    pub deciding: Vec<Deciding>,
    pub fault: Option<(RowRef, ApprovalsProblem)>,
    pub feels: Vec<ApprovalFeel>,
    pub watching: bool,
    pub tickets: u64,
}

impl ApprovalsState {
    pub const fn ticket(&mut self) -> Ticket {
        self.tickets += 1;
        Ticket(self.tickets)
    }

    #[must_use]
    pub fn waiting(&self, call: &RowRef) -> Option<&WaitingApproval> {
        self.queue
            .as_ref()?
            .waiting
            .iter()
            .find(|w| &w.call == call)
    }

    #[must_use]
    pub fn recent(&self, call: &RowRef) -> Option<&RecentApproval> {
        self.queue.as_ref()?.recent.iter().find(|r| &r.call == call)
    }

    #[must_use]
    pub fn sending(&self, call: &RowRef) -> Option<Verdict> {
        self.deciding
            .iter()
            .find(|d| &d.call == call)
            .map(|d| d.verdict)
    }

    // Why: how many requests wait on the person, for a host's badge.
    #[must_use]
    pub fn waiting_count(&self) -> usize {
        self.queue.as_ref().map_or(0, |queue| queue.waiting.len())
    }

    pub fn take_feels(&mut self) -> Vec<ApprovalFeel> {
        std::mem::take(&mut self.feels)
    }

    #[must_use]
    pub fn fault_for(&self, call: &RowRef) -> Option<&ApprovalsProblem> {
        self.fault
            .as_ref()
            .filter(|(at, _)| at == call)
            .map(|(_, problem)| problem)
    }

    #[must_use]
    pub fn load(&self) -> QueueLoad {
        let l = self.locale;
        let failed = |problem: &ApprovalsProblem| match problem {
            ApprovalsProblem::Withheld { .. } => QueueLoad::Refused {
                reason: problem.text(l),
            },
            other => QueueLoad::Failed {
                cause: other.text(l),
            },
        };
        let Some(queue) = &self.queue else {
            return self.read_failed.as_ref().map_or(QueueLoad::Loading, failed);
        };
        let empty = queue.waiting.is_empty() && queue.recent.is_empty();
        match &queue.standing {
            QueueStanding::Connecting => QueueLoad::Loading,
            QueueStanding::Live => QueueLoad::Ready,
            QueueStanding::Failing { problem, .. } if empty => failed(problem),
            QueueStanding::Failing { problem, since } => QueueLoad::Stale {
                since: since.unwrap_or(Elapsed::Now),
                cause: problem.text(l),
            },
        }
    }

    // Why: the queue as its page draws it.
    #[must_use]
    pub fn list(&self) -> ApprovalsModel {
        let queue = self.queue.as_ref();
        ApprovalsModel {
            load: self.load(),
            waiting: queue.map(|q| q.waiting.clone()).unwrap_or_default(),
            recent: queue.map(|q| q.recent.clone()).unwrap_or_default(),
            sending: self.deciding.iter().map(|d| d.call.clone()).collect(),
            locale: self.locale,
        }
    }

    fn face(&self, call: &RowRef) -> RequestFace {
        if let Some(request) = self.waiting(call) {
            return RequestFace::Waiting(Box::new(WaitingRequest {
                request: request.clone(),
                sending: self.sending(call),
                confirming: self.confirm.as_ref() == Some(call),
                reasoning: self.reasoning.as_ref() == Some(call),
                lasting: self.lasting,
                fault: self
                    .fault_for(call)
                    .map(|problem| problem.text(self.locale)),
            }));
        }
        if let Some(decided) = self.recent(call) {
            return RequestFace::Decided(decided.clone());
        }
        if self.queue.is_some() {
            RequestFace::Gone
        } else {
            RequestFace::Loading
        }
    }

    // Why: one request as its page draws it, whichever list holds it.
    #[must_use]
    pub fn request(&self, call: &RowRef) -> RequestModel {
        RequestModel {
            locale: self.locale,
            call: call.clone(),
            face: self.face(call),
        }
    }
}
