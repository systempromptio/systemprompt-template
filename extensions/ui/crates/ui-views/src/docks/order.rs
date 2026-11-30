//! The parts of the docks' state that order and raise the requests: the
//! card's widening step, bringing a waiting request forward, and raising or
//! lowering the Compact sheet.

use super::{DockRequest, DockState};
use crate::transcript::ApprovalPhase;

impl DockState {
    // Why: widening is the card's own confirm step, so the card draws it
    // from its phase; the dock keeps which call it is for its keys.
    pub(super) fn widen(&mut self, call: &str) -> bool {
        let Some(a) = self.approval_mut(call) else {
            return false;
        };
        if a.phase.in_flight() || a.request.always.is_empty() {
            return false;
        }
        a.phase = ApprovalPhase::ConfirmingAlways;
        self.widening = Some(call.to_owned());
        true
    }

    pub(super) fn unwiden(&mut self) -> bool {
        let Some(call) = self.widening.take() else {
            return false;
        };
        if let Some(a) = self.approval_mut(&call)
            && a.phase == ApprovalPhase::ConfirmingAlways
        {
            a.phase = ApprovalPhase::Asking;
        }
        true
    }

    // Why: a waiting request becomes the head; the one it displaces waits
    // second, unchanged, unless its answer is already in flight.
    pub(super) fn bring_forward(&mut self, call: &str) -> bool {
        if self.head().is_some_and(DockRequest::in_flight) {
            return false;
        }
        let Some(at) = self.requests.iter().position(|r| r.call() == call) else {
            return false;
        };
        if at == 0 {
            return false;
        }
        self.unwiden();
        let request = self.requests.remove(at);
        self.requests.insert(0, request);
        self.arrived = None;
        self.returning = None;
        self.sheet.open();
        true
    }

    pub(super) fn set_sheet(&mut self, open: bool) -> bool {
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
    pub fn is_lowered(&self) -> bool {
        !self.sheet.is_open() && !self.sheet.is_dragging()
    }
}
