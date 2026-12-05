//! The part of a press the docks' own state answers: an answer drawn in
//! flight, a stage (widening, a reason) opened or backed out of, an option
//! picked, a restore or retry drawn in flight, the queue stepped through.
//! The host still carries the intent to the session.

use super::request::{AnswerPhase, DockFeel, DockRequest, parse_option};
use super::request_notice::NoticeKind;
use super::request_review::ReviewPhase;
use super::{DockIntent, DockState};
use crate::transcript::{ApprovalPhase, RowRef};

impl DockState {
    // Why: true when anything changed.
    pub fn apply(&mut self, intent: &DockIntent) -> bool {
        if let Some(done) = self.apply_artifact_action(intent) {
            return done;
        }
        match intent {
            DockIntent::Approve(RowRef(call)) => self.decide(call, ApprovalPhase::Approving),
            DockIntent::Deny { row, feedback } => self.deny(row.as_str(), feedback.clone()),
            DockIntent::Widen(RowRef(call)) => self.widen(call),
            DockIntent::ConfirmWiden(RowRef(call)) => {
                self.stage(
                    call,
                    |p| *p == ApprovalPhase::Widening,
                    ApprovalPhase::ApprovingAlways,
                ) && self.felt()
            },
            DockIntent::CancelWiden(RowRef(call)) => self.stage(
                call,
                |p| *p == ApprovalPhase::Widening,
                ApprovalPhase::Asking,
            ),
            DockIntent::OpenReason(RowRef(call)) => {
                self.stage(call, ApprovalPhase::is_open, ApprovalPhase::GivingReason)
            },
            DockIntent::CancelReason(RowRef(call)) => self.stage(
                call,
                |p| *p == ApprovalPhase::GivingReason,
                ApprovalPhase::Asking,
            ),
            DockIntent::ToggleOption(row) => self.toggle(row),
            DockIntent::Answer(RowRef(call)) => self.answer(call),
            DockIntent::Dismiss(RowRef(call)) => self.skip(call),
            DockIntent::Restore(RowRef(id)) => self.restore(id),
            DockIntent::Retry(kind) => self.retry(*kind),
            DockIntent::EditDraft | DockIntent::DiscardDraft => {
                self.clear_notice(NoticeKind::SendFailed)
            },
            DockIntent::Next => self.step(true),
            DockIntent::Previous => self.step(false),
            DockIntent::BringForward(RowRef(id)) => self.bring_forward(id),
            DockIntent::ToggleExpand => {
                let held = self.head().is_some();
                self.expanded = held && !self.expanded;
                held
            },
            DockIntent::Collapse => self.set_sheet(false),
            DockIntent::Expand => self.set_sheet(true),
            DockIntent::SignIn | DockIntent::FocusDock => false,
        }
    }

    // Why: an artifact's action answers Approve (sending, once) and Deny
    // (it leaves); nothing else acts on it.
    fn apply_artifact_action(&mut self, intent: &DockIntent) -> Option<bool> {
        match intent {
            DockIntent::Approve(RowRef(call)) => {
                let a = self.artifact_action_mut(call)?;
                if a.sending {
                    return Some(false);
                }
                a.sending = true;
                a.refused = None;
                Some(self.felt())
            },
            DockIntent::Deny { row, .. } => {
                self.artifact_action(row.as_str())?;
                Some(self.remove(row.as_str()).is_some())
            },
            _ => None,
        }
    }

    fn felt(&mut self) -> bool {
        self.feels.push(DockFeel::Decide);
        true
    }

    // Why: a request moves only from the phases that offer the press, so a
    // second press on an answer in flight sends nothing new.
    fn stage(&mut self, call: &str, from: fn(&ApprovalPhase) -> bool, to: ApprovalPhase) -> bool {
        match self.approval_mut(call) {
            Some(a) if from(&a.phase) => {
                a.phase = to;
                true
            },
            _ => false,
        }
    }

    fn decide(&mut self, call: &str, to: ApprovalPhase) -> bool {
        self.stage(call, ApprovalPhase::is_open, to) && self.felt()
    }

    // Why: a deny from the reason stage carries what was typed when the
    // press brought none of its own.
    fn deny(&mut self, call: &str, feedback: Option<String>) -> bool {
        let Some(a) = self.approval_mut(call) else {
            return false;
        };
        let feedback = match a.phase {
            ApprovalPhase::GivingReason => feedback.or_else(|| a.feedback()),
            _ if a.phase.is_open() => feedback,
            _ => return false,
        };
        a.phase = ApprovalPhase::Denying { feedback };
        self.felt()
    }

    fn widen(&mut self, call: &str) -> bool {
        match self.approval_mut(call) {
            Some(a) if a.phase.is_open() && !a.request.always.is_empty() => {
                a.phase = ApprovalPhase::Widening;
                true
            },
            _ => false,
        }
    }

    fn toggle(&mut self, row: &RowRef) -> bool {
        let Some((call, option)) = parse_option(row) else {
            return false;
        };
        let call = call.to_owned();
        let Some(q) = self.question_mut(&call) else {
            return false;
        };
        let Some(question) = q.current() else {
            return false;
        };
        if option >= question.options.len() || q.phase.in_flight() {
            return false;
        }
        let multiple = question.multiple;
        let at = q.at;
        let Some(set) = q.chosen.get_mut(at) else {
            return false;
        };
        if multiple {
            if !set.remove(&option) {
                set.insert(option);
            }
        } else {
            set.clear();
            set.insert(option);
        }
        true
    }

    fn answer(&mut self, call: &str) -> bool {
        let Some(q) = self.question_mut(call) else {
            return false;
        };
        if !q.can_answer() {
            return false;
        }
        if !q.is_last() {
            q.at += 1;
            return true;
        }
        q.phase = AnswerPhase::Sending;
        self.felt()
    }

    fn skip(&mut self, call: &str) -> bool {
        let Some(q) = self.question_mut(call) else {
            return false;
        };
        if q.phase.in_flight() {
            return false;
        }
        q.phase = AnswerPhase::Skipping;
        self.felt()
    }

    fn restore(&mut self, id: &str) -> bool {
        let review = self.requests.iter_mut().find_map(|r| match r {
            DockRequest::Review(review) if review.id.as_str() == id => Some(review),
            _ => None,
        });
        match review {
            Some(r) if !r.in_flight() => {
                r.phase = ReviewPhase::Restoring;
                self.felt()
            },
            _ => false,
        }
    }

    fn retry(&mut self, kind: NoticeKind) -> bool {
        self.requests.iter_mut().any(|r| match r {
            DockRequest::Notice(n) if n.kind() == kind => n.retry(),
            _ => false,
        })
    }
}
