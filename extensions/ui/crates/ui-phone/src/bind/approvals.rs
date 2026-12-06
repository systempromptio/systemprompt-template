//! The approvals queue as the Approvals section hears it: the client's
//! snapshot as the section's queue, and a decision the instance refused as
//! the refusal of the answer that sent it.

use chrono::{DateTime, Utc};
use systemprompt_harness::client::approvals::{DecidedApproval, Recording};
use systemprompt_mobile::{ApprovalsSnapshot, FeatureFault, FeaturePhase};
use systemprompt_models::sessions::{ApprovalOutcome, ApprovalView, PathAccess, PolicyWidening};
use systemprompt_ui_sections::approvals::model::{
    Decision, RecentApproval, RecentOutcome, WaitingApproval, Widening,
};
use systemprompt_ui_sections::approvals::{
    ApprovalsAnswer, ApprovalsAsked, ApprovalsProblem, Queue, QueueStanding, answer,
};
use systemprompt_ui_sections::row::RowRef;

use super::words::fault_words;
use crate::clock::{elapsed, of_system};
use crate::state::PhoneState;
use systemprompt_ui_components::locale::Locale;

const UNNAMED_CALL: &str = "A held call";

fn problem(locale: Locale, fault: &FeatureFault) -> ApprovalsProblem {
    match fault {
        FeatureFault::Network { .. } => ApprovalsProblem::Unreachable,
        FeatureFault::NotFound { .. } => ApprovalsProblem::Gone,
        other => ApprovalsProblem::Said(fault_words(locale, other)),
    }
}

fn widening(widening: &PolicyWidening) -> Widening {
    match widening {
        PolicyWidening::Path { path, access } => Widening::Path {
            path: path.as_path().display().to_string(),
            write: matches!(access, PathAccess::Write),
        },
        PolicyWidening::Destination(destination) => Widening::Destination {
            host: destination.host.clone(),
            port: destination.port,
        },
    }
}

fn waiting(view: &ApprovalView, now: DateTime<Utc>) -> WaitingApproval {
    WaitingApproval {
        call: RowRef(view.call_id.to_string()),
        tool: view.tool.clone(),
        summary: view.summary.clone(),
        agent: view
            .session
            .as_ref()
            .map(|session| session.agent.to_string())
            .unwrap_or_default(),
        asked: elapsed(now, view.requested_at),
        lapses_in_ms: (view.expires_at - now).num_milliseconds(),
        widening: view.widening.as_ref().map(widening),
        rule: view.rule.clone(),
        lasting_offered: view.session_allow,
    }
}

const fn outcome(decided: &DecidedApproval) -> RecentOutcome {
    let decision = match &decided.outcome {
        ApprovalOutcome::Allowed => Decision::Allowed,
        ApprovalOutcome::AllowedForSession => Decision::AllowedForSession,
        ApprovalOutcome::Denied { .. } => Decision::Denied,
        ApprovalOutcome::TimedOut => return RecentOutcome::TimedOut,
    };
    match decided.recording {
        Recording::Expired => RecentOutcome::Expired,
        Recording::TimedOut => RecentOutcome::TimedOut,
        Recording::Recorded => RecentOutcome::Decided(decision),
        Recording::DecidedElsewhere => RecentOutcome::DecidedElsewhere(decision),
    }
}

fn recent(decided: &DecidedApproval, now: DateTime<Utc>) -> RecentApproval {
    let view = decided.view.as_ref();
    RecentApproval {
        call: RowRef(decided.call_id.to_string()),
        tool: view.map_or_else(|| UNNAMED_CALL.to_owned(), |view| view.tool.clone()),
        summary: view.map(|view| view.summary.clone()).unwrap_or_default(),
        outcome: outcome(decided),
        by: decided
            .decided_by_name
            .clone()
            .or_else(|| decided.decided_by.as_ref().map(ToString::to_string)),
        ago: elapsed(now, decided.decided_at),
    }
}

fn standing(locale: Locale, phase: &FeaturePhase, now: DateTime<Utc>) -> QueueStanding {
    match phase {
        FeaturePhase::Loading => QueueStanding::Connecting,
        FeaturePhase::Empty | FeaturePhase::Content | FeaturePhase::Waiting => QueueStanding::Live,
        FeaturePhase::Stale { since, fault } => QueueStanding::Failing {
            problem: problem(locale, fault),
            since: Some(elapsed(now, of_system(*since))),
        },
        FeaturePhase::Error { fault } => QueueStanding::Failing {
            problem: problem(locale, fault),
            since: None,
        },
    }
}

#[must_use]
pub fn queue(locale: Locale, snapshot: &ApprovalsSnapshot, now: DateTime<Utc>) -> Queue {
    Queue {
        waiting: snapshot.pending.iter().map(|v| waiting(v, now)).collect(),
        recent: snapshot.decided.iter().map(|d| recent(d, now)).collect(),
        standing: standing(locale, &snapshot.phase, now),
    }
}

// Why: the queue as of now, from the snapshot last heard: a new snapshot
// or the minute turning each read it again.
pub(crate) fn hear(s: &mut PhoneState) {
    if let Some(snapshot) = s.heard.approvals.as_ref() {
        let queue = queue(s.locale, snapshot, s.now);
        answer(s, ApprovalsAnswer::Queue(Box::new(queue)));
    }
}

// Why: a decision the instance refused is news once, when a snapshot first
// carries it: the answer that sent it is put back and the reason said. One
// sent from outside the section (a call held in a conversation) is said too.
pub(crate) fn changed(s: &mut PhoneState, snapshot: ApprovalsSnapshot) {
    let was = s
        .heard
        .approvals
        .as_ref()
        .and_then(|h| h.decision_fault.clone());
    let refused = snapshot
        .decision_fault
        .clone()
        .filter(|f| Some(f) != was.as_ref());
    s.heard.approvals = Some(snapshot);
    hear(s);
    if let Some(refused) = refused {
        let call = RowRef(refused.call_id.to_string());
        let problem = problem(s.locale, &refused.fault);
        s.announcements.push(problem.text(s.locale));
        let sent = s.approvals.deciding.iter().find(|d| d.call == call);
        match sent.map(|d| d.ticket) {
            Some(ticket) => {
                let asked = ApprovalsAsked::Decide(ticket);
                answer(s, ApprovalsAnswer::Refused { asked, problem });
            },
            None => s.approvals.fault = Some((call, problem)),
        }
    }
    s.play_approval_feels();
}
