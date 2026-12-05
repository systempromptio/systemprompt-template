//! What the host holds for the composer's place: every request waiting on
//! the person, in the one order, the one the person stepped to, whether the
//! held request is expanded, the one that just arrived, how far the Compact
//! sheet is raised, where focus should go next, and the haptic intents the
//! answers raised since the host last took them. The docks are the only
//! owner of a pending request; the transcript only ever holds records.

use systemprompt_models::session::permission::PermissionRequest;
use systemprompt_ui_components::drawer::DrawerState;
use systemprompt_ui_components::theme::rune::TextEdit;

use super::artifact_action::PendingArtifactAction;
use super::request::{AnswerPhase, DockFeel, DockRequest, PendingQuestion};
use super::request_notice::{DockNotice, NoticeKind};
use super::request_review::{PendingReview, ReviewPhase};
use super::slot::SlotFocus;
use super::strings::DockWords as W;
use crate::transcript::{
    ApprovalFacts, ApprovalOutcome, ApprovalPhase, ApprovalRecord, PendingApproval,
};
use systemprompt_ui_components::locale::{Catalogue, Locale};

/// The docks' state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DockState {
    pub(super) requests: Vec<DockRequest>,
    pub(super) shown: Option<String>,
    pub(super) expanded: bool,
    pub sheet: DrawerState,
    pub(super) arrived: Option<String>,
    pub(super) focus: Option<SlotFocus>,
    pub(super) feels: Vec<DockFeel>,
    pub(super) spare: TextEdit,
    pub locale: Locale,
}

impl DockState {
    // Why: idempotent, so a host that re-reads the session's asks each
    // change pushes each request once.
    pub fn push_approval(&mut self, call: impl Into<String>, request: PermissionRequest) -> bool {
        let facts = ApprovalFacts {
            rule: Some(W::Rule.say(self.locale, &[("permission", request.permission.trim())])),
            ..ApprovalFacts::default()
        };
        self.push(DockRequest::Approval(Box::new(PendingApproval::new(
            call, request, facts,
        ))))
    }

    pub fn push_artifact_action(&mut self, a: PendingArtifactAction) -> bool {
        self.push(DockRequest::ArtifactAction(Box::new(a)))
    }

    #[must_use]
    pub fn artifact_action(&self, call: &str) -> Option<&PendingArtifactAction> {
        self.requests.iter().find_map(|r| match r {
            DockRequest::ArtifactAction(a) if a.call == call => Some(a.as_ref()),
            _ => None,
        })
    }

    pub fn artifact_action_mut(&mut self, call: &str) -> Option<&mut PendingArtifactAction> {
        self.requests.iter_mut().find_map(|r| match r {
            DockRequest::ArtifactAction(a) if a.call == call => Some(a.as_mut()),
            _ => None,
        })
    }

    pub fn push_question(&mut self, question: PendingQuestion) -> bool {
        self.push(DockRequest::Question(Box::new(question)))
    }

    // Why: one review at a time; a newer one replaces the last.
    pub fn set_review(&mut self, review: PendingReview) -> bool {
        if self.review() == Some(&review) {
            return false;
        }
        self.clear_review();
        self.push(DockRequest::Review(review))
    }

    pub fn clear_review(&mut self) -> bool {
        let id = self.review().map(|r| r.id.clone());
        id.is_some_and(|id| self.remove(id.as_str()).is_some())
    }

    #[must_use]
    pub fn review(&self) -> Option<&PendingReview> {
        self.requests.iter().find_map(|r| match r {
            DockRequest::Review(review) => Some(review),
            _ => None,
        })
    }

    // Why: a notice is held once per kind; setting it again replaces it in
    // place, so Offline set twice is one notice that does not arrive twice.
    pub fn set_notice(&mut self, notice: DockNotice) -> bool {
        let id = notice.kind().id();
        match self.requests.iter_mut().find(|r| r.id() == id) {
            Some(DockRequest::Notice(held)) if *held == notice => false,
            Some(held) => {
                *held = DockRequest::Notice(notice);
                true
            },
            None => self.push(DockRequest::Notice(notice)),
        }
    }

    pub fn clear_notice(&mut self, kind: NoticeKind) -> bool {
        self.remove(kind.id()).is_some()
    }

    #[must_use]
    pub fn notice(&self, kind: NoticeKind) -> Option<&DockNotice> {
        self.requests.iter().find_map(|r| match r {
            DockRequest::Notice(n) if n.kind() == kind => Some(n),
            _ => None,
        })
    }

    // Why: a request that becomes the head arrives: it rises, announces and
    // takes focus. One queued behind the head waits without moving it.
    fn push(&mut self, request: DockRequest) -> bool {
        if self.holds(request.id()) {
            return false;
        }
        let id = request.id().to_owned();
        let rank = request.rank();
        if self.head().is_some_and(|h| rank < h.rank()) {
            self.shown = None;
        }
        self.insert_ranked(request);
        if self.head().is_some_and(|h| h.id() == id) {
            self.arrived = Some(id);
            self.expanded = false;
            self.focus = Some(SlotFocus::Dock);
            self.sheet.open();
        }
        true
    }

    // Why: a request leaves whole; when the last one goes, focus returns to
    // the composer's input.
    pub fn remove(&mut self, id: &str) -> Option<DockRequest> {
        let at = self.requests.iter().position(|r| r.id() == id)?;
        let was_head = self.head_at() == Some(at);
        let gone = self.requests.remove(at);
        if self.shown.as_deref() == Some(id) {
            self.shown = None;
        }
        if self.arrived.as_deref() == Some(id) {
            self.arrived = None;
        }
        if self.requests.is_empty() {
            self.focus = Some(SlotFocus::Composer);
        } else if was_head {
            self.focus = Some(SlotFocus::Dock);
        }
        Some(gone)
    }

    #[must_use]
    pub fn holds(&self, id: &str) -> bool {
        self.requests.iter().any(|r| r.id() == id)
    }

    #[must_use]
    pub fn requests(&self) -> &[DockRequest] {
        &self.requests
    }

    #[must_use]
    pub fn head(&self) -> Option<&DockRequest> {
        self.head_at().and_then(|at| self.requests.get(at))
    }

    #[must_use]
    pub const fn waiting(&self) -> usize {
        self.requests.len().saturating_sub(1)
    }

    #[must_use]
    pub fn is_arrival(&self, id: &str) -> bool {
        self.arrived.as_deref() == Some(id)
    }

    #[must_use]
    pub const fn is_expanded(&self) -> bool {
        self.expanded
    }

    // Why: where the host moves focus after this change: the dock on an
    // arrival, the composer's input once the place is empty.
    pub const fn take_focus(&mut self) -> Option<SlotFocus> {
        self.focus.take()
    }

    pub fn take_feels(&mut self) -> Vec<DockFeel> {
        std::mem::take(&mut self.feels)
    }

    #[must_use]
    pub fn approval(&self, call: &str) -> Option<&PendingApproval> {
        self.requests.iter().find_map(|r| match r {
            DockRequest::Approval(a) if a.call == call => Some(a.as_ref()),
            _ => None,
        })
    }

    #[must_use]
    pub fn question(&self, call: &str) -> Option<&PendingQuestion> {
        self.requests.iter().find_map(|r| match r {
            DockRequest::Question(q) if q.call == call => Some(q.as_ref()),
            _ => None,
        })
    }

    pub(super) fn approval_mut(&mut self, call: &str) -> Option<&mut PendingApproval> {
        self.requests.iter_mut().find_map(|r| match r {
            DockRequest::Approval(a) if a.call == call => Some(a.as_mut()),
            _ => None,
        })
    }

    pub(super) fn question_mut(&mut self, call: &str) -> Option<&mut PendingQuestion> {
        self.requests.iter_mut().find_map(|r| match r {
            DockRequest::Question(q) if q.call == call => Some(q.as_mut()),
            _ => None,
        })
    }

    // Why: the server took the answer this window sent; the request leaves
    // and an approval comes back as the record of what was decided, for the
    // transcript's list in the same change. An approval that is not sending
    // an answer has nothing to confirm: it stays, rather than being recorded
    // with a decision nobody sent.
    pub fn confirm(&mut self, id: &str) -> Option<ApprovalRecord> {
        let decided = match self.approval(id) {
            Some(a) => Some(a.phase.sending()?),
            None => None,
        };
        let gone = self.remove(id)?;
        self.feels.push(DockFeel::Success);
        let (DockRequest::Approval(approval), Some(decision)) = (gone, decided) else {
            return None;
        };
        Some(approval.settle(ApprovalOutcome::Decided(decision)))
    }

    // Why: the instance recorded an outcome this window did not send (on
    // another surface, or a timeout): the approval leaves as that record.
    pub fn settle(&mut self, call: &str, outcome: ApprovalOutcome) -> Option<ApprovalRecord> {
        self.approval(call)?;
        match self.remove(call)? {
            DockRequest::Approval(approval) => Some(approval.settle(outcome)),
            _ => None,
        }
    }

    // Why: the server refused what was sent; the request rolls back with
    // the cause shown on it, and a notice's retry returns to idle.
    pub fn refuse(&mut self, id: &str, cause: impl Into<String>) -> bool {
        let cause = cause.into();
        let Some(held) = self.requests.iter_mut().find(|r| r.id() == id) else {
            return false;
        };
        match held {
            DockRequest::Approval(a) => a.phase = ApprovalPhase::Refused { cause },
            DockRequest::Question(q) => q.phase = AnswerPhase::Refused { cause },
            DockRequest::Review(r) => r.phase = ReviewPhase::Refused { cause },
            DockRequest::Notice(n) => n.settle_retry(),
            DockRequest::ArtifactAction(a) => {
                a.sending = false;
                a.refused = Some(cause);
            },
        }
        self.feels.push(DockFeel::Refusal);
        true
    }

    // Why: the free-text lens of the held request: a question's own words
    // or an approval's reason. A request gone between a build and an edit
    // writes to a spare buffer nothing reads.
    pub fn text_mut(&mut self, id: &str) -> &mut TextEdit {
        let at = self.requests.iter().position(|r| r.id() == id);
        match at.map(|i| &mut self.requests[i]) {
            Some(DockRequest::Question(q)) => &mut q.text,
            Some(DockRequest::Approval(a)) => &mut a.reason,
            _ => &mut self.spare,
        }
    }
}
