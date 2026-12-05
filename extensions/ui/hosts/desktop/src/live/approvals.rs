//! The approvals' side of the live state:
//!
//! every request the open session waits on is held by the docks once, an answer
//! this window sent becomes the call's record once the engine takes it, and one
//! decided elsewhere leaves the docks as decided elsewhere.
//!
//! Presence is the docks' (`holds`), an answer in flight is the request's
//! phase; nothing else is kept.

use systemprompt_engine::run::Reply;
use systemprompt_models::session::permission::PermissionRequest;
use systemprompt_ui_views::docks::DockRequest;
use systemprompt_ui_views::transcript::{ApprovalDecision, ApprovalOutcome, ApprovalPhase};

use super::{Effect, LiveApp};

// Why: the cause shown on an answer the engine has stopped waiting for.
pub const ANSWER_LAPSED: &str = "This request was already answered or has lapsed.";

const fn decision(reply: &Reply) -> ApprovalDecision {
    match reply {
        Reply::Once => ApprovalDecision::Allowed,
        Reply::Always => ApprovalDecision::AllowedAlways,
        Reply::Reject { .. } => ApprovalDecision::Denied,
    }
}

// Why: what an answer in flight tells the engine; a denial carries the
// reason the person typed, unchanged.
#[must_use]
pub fn reply_of(phase: &ApprovalPhase) -> Option<Reply> {
    match phase {
        ApprovalPhase::Approving => Some(Reply::Once),
        ApprovalPhase::ApprovingAlways => Some(Reply::Always),
        ApprovalPhase::Denying { feedback } => Some(Reply::Reject {
            feedback: feedback.clone(),
        }),
        _ => None,
    }
}

impl LiveApp {
    // Why: every request the open session waits on is held once. A call
    // already recorded was just decided here and the engine's list has not
    // caught up, so it is not asked again. A held request the engine no
    // longer lists, with no answer of this window's in flight, was settled
    // where the window cannot see how.
    pub(super) fn dock_pending(&mut self) {
        let Some(open) = self.open.as_ref() else {
            return;
        };
        let asks: Vec<(String, PermissionRequest)> = open
            .permissions
            .iter()
            .map(|ask| {
                let request = PermissionRequest {
                    permission: ask.permission.clone(),
                    patterns: ask.patterns.clone(),
                    always: ask.always.clone(),
                    title: ask.title.clone(),
                    metadata: ask.metadata.clone(),
                };
                (ask.call_id.as_str().to_owned(), request)
            })
            .collect();
        let gone: Vec<String> = self
            .dock
            .requests()
            .iter()
            .filter_map(|r| match r {
                DockRequest::Approval(a)
                    if !a.phase.in_flight() && !asks.iter().any(|(call, _)| *call == a.call) =>
                {
                    Some(a.call.clone())
                },
                _ => None,
            })
            .collect();
        for call in gone {
            if let Some(record) = self.dock.settle(&call, ApprovalOutcome::NotFound) {
                self.transcript.record_outcome(record);
            }
        }
        for (call, request) in asks {
            if self.transcript.record(&call).is_none() {
                // Why: discard-ok: false says the docks already hold the call.
                let _held = self.dock.push_approval(call, request);
            }
        }
        self.hear_approvals();
    }

    // Why: answered somewhere this window did not answer it (the engine
    // timed it out, or another surface decided): it leaves the docks as
    // decided elsewhere. An answer of this window's in flight waits for the
    // engine's word on it instead.
    pub(super) fn decided_elsewhere(&mut self, call: &str, reply: &Reply) {
        if self.dock.approval(call).is_none_or(|a| a.phase.in_flight()) {
            return;
        }
        let outcome = ApprovalOutcome::DecidedElsewhere {
            decision: decision(reply),
            by: None,
        };
        if let Some(record) = self.dock.settle(call, outcome) {
            self.transcript.record_outcome(record);
        }
    }

    // Why: the docks have moved the approval to its answer in flight (a
    // second press while one is in flight changes nothing, so sends
    // nothing); the phase says what the engine is told, a typed reason
    // with a denial.
    pub(super) fn send_reply(&mut self, call: String) {
        let Some(reply) = self.dock.approval(&call).and_then(|a| reply_of(&a.phase)) else {
            return;
        };
        let permission = self
            .open
            .as_ref()
            .and_then(|o| o.permission(&call))
            .map(|ask| ask.id.clone());
        let Some(permission) = permission else {
            self.dock.refuse(&call, ANSWER_LAPSED);
            return;
        };
        self.push(Effect::Reply {
            call,
            permission,
            reply,
        });
    }

    pub(super) fn replied(&mut self, call: &str, accepted: bool) {
        if !accepted {
            self.dock.refuse(call, ANSWER_LAPSED);
            self.approval_replied(call, false);
            return;
        }
        if let Some(record) = self.dock.confirm(call) {
            self.transcript.record_outcome(record);
        }
        self.approval_replied(call, true);
        self.rebuild();
    }
}
