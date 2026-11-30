//! What the host holds for the docks: the requests waiting on the person,
//! oldest first, the approval being widened, the request that rose or flew
//! back, how far the Compact sheet is raised, and the haptic intents the
//! answers raised since the host last took them.

use systemprompt_engine::tools::PermissionRequest;
use systemprompt_ui_components::drawer::DrawerState;
use systemprompt_ui_components::theme::rune::TextEdit;

use super::request::{AnswerPhase, DockFeel, DockRequest, PendingQuestion, parse_option};
use super::{DockIntent, strings};
use crate::transcript::{ApprovalDecision, ApprovalFacts, ApprovalPhase, PendingApproval, RowRef};

/// The docks' state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DockState {
    pub requests: Vec<DockRequest>,
    pub widening: Option<String>,
    pub sheet: DrawerState,
    pub(super) returning: Option<String>,
    pub(super) arrived: Option<String>,
    feels: Vec<DockFeel>,
    spare: TextEdit,
}

impl DockState {
    pub fn push_approval(&mut self, call: impl Into<String>, request: PermissionRequest) {
        let facts = ApprovalFacts {
            rule: Some(strings::rule(request.permission.trim())),
            ..ApprovalFacts::default()
        };
        self.push(DockRequest::Approval(Box::new(PendingApproval {
            call: call.into(),
            request,
            facts,
            phase: ApprovalPhase::Asking,
        })));
    }

    pub fn push_question(&mut self, question: PendingQuestion) {
        self.push(DockRequest::Question(Box::new(question)));
    }

    // Why: only a request that finds the docks empty rises from the
    // composer; one queued behind another moves up into place when the head
    // resolves.
    fn push(&mut self, request: DockRequest) {
        if self.requests.is_empty() {
            self.arrived = Some(request.call().to_owned());
            self.sheet.open();
        }
        self.requests.push(request);
    }

    #[must_use]
    pub fn is_arrival(&self, call: &str) -> bool {
        self.arrived.as_deref() == Some(call)
    }

    // Why: a confirmation the server withdrew after the card had moved into
    // the transcript (the run could not resume): the host takes the card out
    // of the transcript's list in the same change and it flies back to the
    // head of the docks, asking again with the cause.
    pub fn restore(&mut self, mut approval: PendingApproval, cause: impl Into<String>) {
        approval.phase = ApprovalPhase::Refused {
            cause: cause.into(),
        };
        self.returning = Some(approval.call.clone());
        self.requests
            .insert(0, DockRequest::Approval(Box::new(approval)));
        self.feels.push(DockFeel::Refusal);
    }

    // Why: a request flying back from the transcript does not rise; its
    // card's matched flight carries it.
    #[must_use]
    pub fn is_returning(&self, call: &str) -> bool {
        self.returning.as_deref() == Some(call)
    }

    #[must_use]
    pub fn head(&self) -> Option<&DockRequest> {
        self.requests.first()
    }

    #[must_use]
    pub fn waiting(&self) -> usize {
        self.requests.len().saturating_sub(1)
    }

    #[must_use]
    pub fn is_widening(&self, call: &str) -> bool {
        self.widening.as_deref() == Some(call)
    }

    pub(super) fn approval_mut(&mut self, call: &str) -> Option<&mut PendingApproval> {
        self.requests.iter_mut().find_map(|r| match r {
            DockRequest::Approval(a) if a.call == call => Some(a.as_mut()),
            _ => None,
        })
    }

    fn question_mut(&mut self, call: &str) -> Option<&mut PendingQuestion> {
        self.requests.iter_mut().find_map(|r| match r {
            DockRequest::Question(q) if q.call == call => Some(q.as_mut()),
            _ => None,
        })
    }

    fn decide(&mut self, call: &str, phase: ApprovalPhase) -> bool {
        let Some(approval) = self.approval_mut(call) else {
            return false;
        };
        if approval.phase.in_flight() {
            return false;
        }
        approval.phase = phase;
        self.widening = None;
        self.returning = None;
        self.feels.push(DockFeel::Decide);
        true
    }

    // Why: the part of an intent the dock's own state answers (an answer
    // drawn in flight, widening opened or closed, an option picked); the
    // host still carries the intent to the session. True when anything
    // changed.
    pub fn apply(&mut self, intent: &DockIntent) -> bool {
        match intent {
            DockIntent::Approve(RowRef(call)) => self.decide(call, ApprovalPhase::Approving),
            DockIntent::Deny(RowRef(call)) => self.decide(call, ApprovalPhase::Denying),
            DockIntent::Widen(RowRef(call)) => self.widen(call),
            DockIntent::ConfirmWiden(RowRef(call)) => {
                self.is_widening(call) && self.decide(call, ApprovalPhase::ApprovingAlways)
            },
            DockIntent::CancelWiden(_) => self.unwiden(),
            DockIntent::BringForward(RowRef(call)) => self.bring_forward(call),
            DockIntent::Collapse => self.set_sheet(false),
            DockIntent::Expand => self.set_sheet(true),
            DockIntent::ToggleOption(row) => self.toggle(row),
            DockIntent::Answer(RowRef(call)) => self.answer(call),
            DockIntent::Dismiss(RowRef(call)) => self.skip(call),
            DockIntent::FocusDock => false,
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
        let set = &mut q.chosen[at];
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
        if q.is_last() {
            q.phase = AnswerPhase::Sending;
            self.feels.push(DockFeel::Decide);
        } else {
            q.at += 1;
        }
        true
    }

    fn skip(&mut self, call: &str) -> bool {
        let Some(q) = self.question_mut(call) else {
            return false;
        };
        if q.phase.in_flight() {
            return false;
        }
        q.phase = AnswerPhase::Skipping;
        self.feels.push(DockFeel::Decide);
        true
    }

    // Why: the server took the answer; the request leaves the docks. An
    // approval comes back for the host to put in the transcript's list in
    // the same change, so its card travels into its row as one flight.
    pub fn confirm(&mut self, call: &str) -> Option<PendingApproval> {
        let at = self.requests.iter().position(|r| r.call() == call)?;
        self.feels.push(DockFeel::Success);
        if self.is_widening(call) {
            self.widening = None;
        }
        if self.is_returning(call) {
            self.returning = None;
        }
        // Why: the card lands as what was decided, never still "Approving".
        match self.requests.remove(at) {
            DockRequest::Approval(mut a) => {
                let decision = match a.phase {
                    ApprovalPhase::Denying => ApprovalDecision::Denied,
                    ApprovalPhase::ApprovingAlways => ApprovalDecision::AllowedAlways,
                    _ => ApprovalDecision::Allowed,
                };
                a.phase = ApprovalPhase::Decided(decision);
                Some(*a)
            },
            DockRequest::Question(_) => None,
        }
    }

    // Why: the server refused the answer; the request rolls back to asking,
    // with the cause shown on it.
    pub fn refuse(&mut self, call: &str, cause: impl Into<String>) {
        let cause = cause.into();
        let found = if let Some(a) = self.approval_mut(call) {
            a.phase = ApprovalPhase::Refused { cause };
            true
        } else if let Some(q) = self.question_mut(call) {
            q.phase = AnswerPhase::Refused { cause };
            true
        } else {
            false
        };
        if found {
            self.feels.push(DockFeel::Refusal);
        }
    }

    pub fn take_feels(&mut self) -> Vec<DockFeel> {
        std::mem::take(&mut self.feels)
    }

    // Why: the free-text field's lens; a request gone between a build and
    // an edit writes to a spare buffer nothing reads.
    pub fn text_mut(&mut self, call: &str) -> &mut TextEdit {
        let at = self.requests.iter().position(|r| r.call() == call);
        match at.map(|i| &mut self.requests[i]) {
            Some(DockRequest::Question(q)) => &mut q.text,
            _ => &mut self.spare,
        }
    }
}
