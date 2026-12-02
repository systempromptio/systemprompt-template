//! One request of the Approvals destination: the request as its page reads
//! it ([`card`]), pending or settled, and its page drawn from that.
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
use systemprompt_ui_components::theme::rune::{El, col};

use super::PhoneShell;
use super::approvals::{ApprovalsSlot, CardIntent, Decision, slot};
use super::approvals_answers::{request_card, settled_card};
use super::approvals_model::{cause, settled, subject, utc};
use crate::frame::SizeClass;
use crate::governance::{Failure, failed, skeleton_rows, touch_height, two_line_height};
use crate::transcript::{
    ApprovalFacts, ApprovalOutcome as RecordOutcome, ApprovalPhase, ApprovalRecord, PendingApproval,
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
    PendingApproval::new(
        call,
        PermissionRequest {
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
        ApprovalFacts {
            agent: view.map(|v| v.agent.as_str().to_owned()),
            rule: None,
            lapses_in_ms: view.map(|v| (v.expires_at - now).num_milliseconds()),
            decided_at_ms: None,
        },
    )
}

// Why: what the instance said of the last answer to this call: a call it
// does not know is no longer held; any other refusal rolls the request back
// to asking with its cause.
fn rolled_back(fault: &FeatureFault) -> Option<ApprovalPhase> {
    let words = match fault {
        FeatureFault::NotFound { .. } => return None,
        FeatureFault::PolicyDenied | FeatureFault::Forbidden { .. } => POLICY,
        FeatureFault::Network { .. } => OFFLINE,
        FeatureFault::Protocol { .. } => DROPPED,
        other => cause(other),
    };
    Some(ApprovalPhase::Refused {
        cause: words.to_owned(),
    })
}

fn in_flight(sent: Option<&Decision>) -> ApprovalPhase {
    match sent {
        Some(Decision::Deny { feedback }) => ApprovalPhase::Denying {
            feedback: feedback.clone(),
        },
        Some(Decision::AllowForSession) => ApprovalPhase::ApprovingAlways,
        Some(Decision::Allow) | None => ApprovalPhase::Approving,
    }
}

/// One request as its page draws it.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum CardPage {
    Loading,
    Failed(String),
    Asking(Box<PendingApproval>),
    Settled(Box<ApprovalRecord>),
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
        let deciding = snapshot.deciding.iter().any(|c| c.as_str() == call);
        let refused = fault.map(rolled_back);
        if !deciding && refused == Some(None) {
            return CardPage::Settled(Box::new(held.settle(RecordOutcome::NotFound)));
        }
        held.phase = if deciding {
            in_flight(slot.sent.get(call))
        } else if let Some(Some(phase)) = refused {
            phase
        } else if slot.confirming.as_deref() == Some(call) {
            ApprovalPhase::Widening
        } else {
            ApprovalPhase::Asking
        };
        return CardPage::Asking(Box::new(held));
    }
    if let Some(done) = snapshot.decided.iter().find(|d| d.call_id.as_str() == call) {
        let mut held = request(call, done.view.as_ref(), now);
        held.facts.lapses_in_ms = None;
        held.facts.decided_at_ms = Some(done.decided_at.timestamp_millis());
        return CardPage::Settled(Box::new(held.settle(settled(done))));
    }
    match (fault, &snapshot.phase) {
        (Some(FeatureFault::NotFound { .. }), _) => {
            let gone = request(call, None, now);
            CardPage::Settled(Box::new(gone.settle(RecordOutcome::NotFound)))
        },
        (Some(fault), _) | (None, FeaturePhase::Error { fault }) => {
            CardPage::Failed(cause(fault).to_owned())
        },
        (None, _) => CardPage::Loading,
    }
}

// Why: the card's retry raises the card's own intent, so the touch table
// names the control that reaches it.
fn refresh(shell: &mut PhoneShell) {
    super::approvals::answer(shell, CardIntent::Refresh);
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
        CardPage::Asking(approval) => request_card(t, shell, held, &approval, size),
        CardPage::Settled(record) => settled_card(t, held, &record, size),
    };
    col()
        .key("approval-request")
        .w_full()
        .h_full()
        .py(s.lg)
        .fill(t.kit.c.layer_01)
        .child(crate::look::column("approval-column", body))
}
