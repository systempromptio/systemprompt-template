//! One request of the Approvals destination: the request as the approval
//! card reads it ([`card`]), and its page drawn from that.
//!
//! A waiting request is asking, or in flight with the answer this phone
//! sent, or rolled back with the cause the instance gave; one decided is
//! settled with the outcome it recorded. A call the queue does not hold is
//! loading while it is read by id, no longer held when the instance does
//! not know it, and a failure when the read failed.

use chrono::{DateTime, Utc};
use systemprompt_mobile::{ApprovalView, FeatureFault, FeaturePhase, PathAccess, PolicyWidening};
use systemprompt_screens::tools::PermissionRequest;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col};

use super::PhoneShell;
use super::approvals::{ApprovalsAsk, ApprovalsSlot, Decision, REASON, answer, reason, slot};
use super::approvals_model::{cause, settled, subject, utc};
use crate::frame::SizeClass;
use crate::governance::{
    Failure, PageLoad, failed, skeleton_rows, stale_line, touch_height, two_line_height,
};
use crate::transcript::{
    ApprovalFacts, ApprovalPhase, CardFrame, DenyFeedback, PendingApproval, approval_card_with,
};

const OFFLINE: &str = "The instance could not be reached, so nothing was decided";
const DROPPED: &str = "The answer was lost on the way back; the request is still waiting";
const POLICY: &str = "A policy of the instance refuses this answer";
const UNAVAILABLE: &str = "Request unavailable";
const RETRY: &str = "Retry";
// Why: the placeholder stands for one card, a few lines tall.
const SKELETON_ROWS: usize = 3;

fn widening(widening: &PolicyWidening) -> String {
    match widening {
        PolicyWidening::Path { path, access } => {
            let verb = match access {
                PathAccess::Read => "read",
                PathAccess::Write => "write",
            };
            format!("{verb} {}", path.as_path().display())
        },
        PolicyWidening::Destination(to) => format!("{}:{}", to.host, to.port),
    }
}

fn request(call: &str, view: Option<&ApprovalView>, now: DateTime<Utc>) -> PendingApproval {
    let (title, summary) = subject(view);
    PendingApproval {
        call: call.to_owned(),
        request: PermissionRequest {
            permission: title.clone(),
            patterns: (!summary.is_empty())
                .then_some(summary)
                .into_iter()
                .collect(),
            always: view
                .and_then(|v| v.widening.as_ref())
                .map(widening)
                .into_iter()
                .collect(),
            title,
            metadata: Default::default(),
        },
        facts: ApprovalFacts {
            agent: view.map(|v| v.agent.as_str().to_owned()),
            rule: None,
            lapses_in_ms: view.map(|v| (v.expires_at - now).num_milliseconds()),
            decided_at_ms: None,
        },
        phase: ApprovalPhase::Asking,
    }
}

// Why: what the instance said of the last answer to this call: a call it
// does not know is no longer held; any other refusal rolls the request back
// to asking with its cause.
fn rolled_back(fault: &FeatureFault) -> ApprovalPhase {
    let words = match fault {
        FeatureFault::NotFound { .. } => return ApprovalPhase::NotFound,
        FeatureFault::PolicyDenied | FeatureFault::Forbidden { .. } => POLICY,
        FeatureFault::Network { .. } => OFFLINE,
        FeatureFault::Protocol { .. } => DROPPED,
        other => cause(other),
    };
    ApprovalPhase::Refused {
        cause: words.to_owned(),
    }
}

const fn in_flight(sent: Option<&Decision>) -> ApprovalPhase {
    match sent {
        Some(Decision::Deny { .. }) => ApprovalPhase::Denying,
        Some(Decision::AllowForSession) => ApprovalPhase::ApprovingAlways,
        Some(Decision::Allow) | None => ApprovalPhase::Approving,
    }
}

/// One request as its page draws it.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum CardPage {
    Loading,
    Failed(String),
    Card(Box<PendingApproval>),
}

#[must_use]
pub(super) fn card(slot: &ApprovalsSlot, call: &str) -> CardPage {
    let snapshot = &slot.snapshot;
    let now = utc(slot.now);
    let fault = snapshot
        .decision_fault
        .as_ref()
        .filter(|f| f.call_id.as_str() == call)
        .map(|f| &f.fault);
    if let Some(view) = snapshot.pending.iter().find(|v| v.call_id.as_str() == call) {
        let mut held = request(call, Some(view), now);
        held.phase = if snapshot.deciding.iter().any(|c| c.as_str() == call) {
            in_flight(slot.sent.get(call))
        } else if let Some(fault) = fault {
            rolled_back(fault)
        } else if slot.confirming.as_deref() == Some(call) {
            ApprovalPhase::ConfirmingAlways
        } else {
            ApprovalPhase::Asking
        };
        return CardPage::Card(Box::new(held));
    }
    if let Some(done) = snapshot.decided.iter().find(|d| d.call_id.as_str() == call) {
        let mut held = request(call, done.view.as_ref(), now);
        held.facts.lapses_in_ms = None;
        held.facts.decided_at_ms = Some(done.decided_at.timestamp_millis());
        held.phase = settled(done);
        return CardPage::Card(Box::new(held));
    }
    match (fault, &snapshot.phase) {
        (Some(FeatureFault::NotFound { .. }), _) => {
            let mut gone = request(call, None, now);
            gone.phase = ApprovalPhase::NotFound;
            CardPage::Card(Box::new(gone))
        },
        (Some(fault), _) | (None, FeaturePhase::Error { fault }) => {
            CardPage::Failed(cause(fault).to_owned())
        },
        (None, _) => CardPage::Loading,
    }
}

fn refresh(shell: &mut PhoneShell) {
    shell.ask(super::HostAction::Approvals(ApprovalsAsk::Refresh));
}

/// The page of one request: its card, under the stale line while the
/// queue is kept after a failed refresh.
pub(super) fn card_page(t: &Tokens, shell: &PhoneShell, call: &str, size: SizeClass) -> El {
    let s = &t.layout.space;
    let held = slot(shell);
    let page = held.map_or(CardPage::Loading, |slot| card(slot, call));
    let body = match page {
        CardPage::Loading => skeleton_rows(
            t,
            "approval-loading",
            SKELETON_ROWS,
            two_line_height(t, size),
            t.kit.c.layer_01,
        ),
        CardPage::Failed(cause) => {
            let retry = ButtonProps::new("approval-retry", RETRY)
                .kind(ButtonKind::Secondary)
                .size(ButtonSize::Small)
                .view(t, refresh)
                .min_h(touch_height(t, size));
            let failure = Failure {
                key: "approval-failed",
                title: UNAVAILABLE,
                cause: &cause,
            };
            failed(t, &failure, size, retry)
        },
        CardPage::Card(approval) => {
            let mut frame = CardFrame::default();
            if let Some(PageLoad::Stale { since, cause }) = held.map(|slot| &slot.list.load) {
                frame
                    .top
                    .push(stale_line(t, "approval-stale", *since, cause, size));
            }
            let empty = TextEdit::default();
            let feedback = DenyFeedback {
                draft: shell.drafts.get(REASON).unwrap_or(&empty),
                edit: reason,
            };
            approval_card_with(t, &approval, size, answer, frame, Some(feedback))
        },
    };
    col()
        .key("approval-request")
        .w_full()
        .h_full()
        .py(s.lg)
        .fill(t.kit.c.layer_01)
        .child(crate::look::column("approval-column", body))
}
