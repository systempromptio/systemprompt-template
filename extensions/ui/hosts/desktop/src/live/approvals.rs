//! The approval dock's side of the live state: every request the open
//! session waits on is in the dock once, an answer this window sent lands
//! in its transcript row once the engine takes it, and one decided
//! elsewhere leaves the dock as decided elsewhere.

use systemprompt_engine::run::Reply;
use systemprompt_engine::tools::PermissionRequest;
use systemprompt_ui_views::transcript::{ApprovalDecision, ApprovalPhase};

use super::LiveApp;

// Why: the cause shown on an answer the engine has stopped waiting for.
pub const ANSWER_LAPSED: &str = "This request was already answered or has lapsed.";

const fn decision(reply: &Reply) -> ApprovalDecision {
    match reply {
        Reply::Once => ApprovalDecision::Allowed,
        Reply::Always => ApprovalDecision::AllowedAlways,
        Reply::Reject { .. } => ApprovalDecision::Denied,
    }
}

impl LiveApp {
    // Why: every request the open session waits on is in the dock once.
    pub(super) fn dock_pending(&mut self) {
        let Some(open) = self.open.as_ref() else {
            return;
        };
        for ask in &open.permissions {
            let call = ask.call_id.as_str().to_owned();
            if self.docked.insert(call.clone()) {
                self.dock.push_approval(
                    call,
                    PermissionRequest {
                        permission: ask.permission.clone(),
                        patterns: ask.patterns.clone(),
                        always: ask.always.clone(),
                        title: ask.title.clone(),
                        metadata: ask.metadata.clone(),
                    },
                );
            }
        }
    }

    // Why: answered somewhere this window did not answer it (the engine
    // timed it out, or another surface decided): it leaves the dock as
    // decided elsewhere.
    pub(super) fn decided_elsewhere(&mut self, call: &str, reply: &Reply) {
        if self.answering.contains(call) || !self.docked.remove(call) {
            return;
        }
        if let Some(mut approval) = self.dock.confirm(call) {
            approval.phase = ApprovalPhase::DecidedElsewhere {
                decision: decision(reply),
                by: None,
            };
            self.transcript.approvals.push(approval);
        }
    }

    pub(super) fn replied(&mut self, call: &str, accepted: bool) {
        self.answering.remove(call);
        if !accepted {
            self.dock.refuse(call, ANSWER_LAPSED);
            return;
        }
        self.docked.remove(call);
        if let Some(approval) = self.dock.confirm(call) {
            self.transcript.approvals.push(approval);
        }
        self.rebuild();
    }
}
