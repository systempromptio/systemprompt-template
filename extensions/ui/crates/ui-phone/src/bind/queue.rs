//! The approvals queue and the runs.

// JSON: a session event's body is the AG-UI payload as the instance sent it;
// its shape varies by event type, so the line's text is searched for by field.
use serde_json::Value;
use systemprompt_harness::client::approvals::{DecidedApproval, Recording};
use systemprompt_mobile::{
    ApprovalsSnapshot, FeatureFault, RunDetailSnapshot, RunFilter, RunListSnapshot, RunStart,
    SessionEvent, StreamPhase,
};
use systemprompt_models::agui::AgUiEventType;
use systemprompt_models::sessions::{
    ApprovalOutcome, ApprovalView, ExecutionMode, ModeAvailability, ModeUnavailable, PathAccess,
    PolicyWidening, SessionState, SessionSummary,
};

use super::words::{fault_words, is_network, phase};
use crate::clock::of_system;
use crate::model::{
    ApprovalRow, ApprovalsModel, Connection, DecidedRow, EventLine, RunDetailModel, RunRow,
    RunScope, RunsModel, StartDraft, StartOutcome, Tone,
};
use crate::platform::HapticKind;
use crate::route::Screen;
use crate::state::PhoneState;

fn widening(widening: &PolicyWidening) -> String {
    match widening {
        PolicyWidening::Path { path, access } => {
            let access = match access {
                PathAccess::Read => "read",
                PathAccess::Write => "write",
            };
            format!("Grants {access} access to {}", path.as_path().display())
        },
        PolicyWidening::Destination(destination) => format!(
            "Grants network access to {}:{}",
            destination.host, destination.port
        ),
    }
}

fn pending(view: &ApprovalView, snapshot: &ApprovalsSnapshot) -> ApprovalRow {
    ApprovalRow {
        id: view.call_id.to_string(),
        tool: view.tool.clone(),
        agent: view.agent.to_string(),
        summary: view.summary.clone(),
        widening: view.widening.as_ref().map(widening),
        rule: view.rule.clone(),
        requested_at: view.requested_at,
        expires_at: view.expires_at,
        deciding: snapshot.deciding.contains(&view.call_id),
    }
}

fn decided(decided: &DecidedApproval) -> DecidedRow {
    let (outcome, tone) = match (&decided.recording, &decided.outcome) {
        (Recording::Expired, _) => ("Expired before a decision", Tone::Neutral),
        (_, ApprovalOutcome::Allowed) => ("Allowed", Tone::Good),
        (_, ApprovalOutcome::AllowedForSession) => ("Allowed for this session", Tone::Good),
        (_, ApprovalOutcome::Denied { .. }) => ("Denied", Tone::Bad),
        (_, ApprovalOutcome::TimedOut) => ("Timed out", Tone::Neutral),
    };
    DecidedRow {
        id: decided.call_id.to_string(),
        tool: decided
            .view
            .as_ref()
            .map_or_else(|| "A held call".to_owned(), |view| view.tool.clone()),
        outcome: outcome.to_owned(),
        tone,
        by: decided
            .decided_by_name
            .clone()
            .or_else(|| decided.decided_by.as_ref().map(ToString::to_string)),
        at: decided.decided_at,
        elsewhere: decided.recording == Recording::DecidedElsewhere,
    }
}

#[must_use]
pub fn approvals(snapshot: &ApprovalsSnapshot) -> ApprovalsModel {
    ApprovalsModel {
        phase: phase(&snapshot.phase),
        pending: snapshot
            .pending
            .iter()
            .map(|view| pending(view, snapshot))
            .collect(),
        decided: snapshot.decided.iter().map(decided).collect(),
        opened: snapshot.opened.as_ref().map(ToString::to_string),
        fault: snapshot
            .decision_fault
            .as_ref()
            .map(|fault| (fault.call_id.to_string(), fault_words(&fault.fault))),
    }
}

const fn state_words(state: &SessionState) -> (&'static str, Tone) {
    match state {
        SessionState::Running => ("Running", Tone::Active),
        SessionState::AwaitingApproval => ("Waiting for approval", Tone::Waiting),
        SessionState::Idle => ("Idle", Tone::Neutral),
        SessionState::Offline => ("Offline", Tone::Neutral),
        SessionState::Completed => ("Completed", Tone::Good),
        SessionState::Failed => ("Failed", Tone::Bad),
        SessionState::Cancelled => ("Cancelled", Tone::Neutral),
    }
}

pub(crate) const fn mode_words(mode: &ExecutionMode) -> &'static str {
    match mode {
        ExecutionMode::Unrestricted => "Local",
        ExecutionMode::Sandboxed => "Sandboxed",
        ExecutionMode::Remote => "Remote",
    }
}

#[must_use]
pub fn run_row(summary: &SessionSummary) -> RunRow {
    let (state, tone) = state_words(&summary.state);
    RunRow {
        id: summary.context_id.to_string(),
        title: summary.title.clone(),
        agent: summary.agent.to_string(),
        state: state.to_owned(),
        tone,
        mode: mode_words(&summary.mode).to_owned(),
        pending: summary.pending_approvals,
        created_at: summary.created_at,
        updated_at: summary.updated_at,
    }
}

const fn unavailable_words(reason: &ModeUnavailable) -> &'static str {
    match reason {
        ModeUnavailable::NotOnThisSurface => "Runs cannot be started from the phone.",
        ModeUnavailable::NotEnabledOnThisInstance => {
            "Remote runs are not enabled on this instance."
        },
        ModeUnavailable::NoSandboxBackend => "The instance has no sandbox to run in.",
        ModeUnavailable::DisabledByInstance => "The instance has turned remote runs off.",
        ModeUnavailable::DisabledByAdministrator => {
            "Your administrator has turned remote runs off."
        },
    }
}

fn scope(filter: &RunFilter) -> RunScope {
    let finished = |state: &SessionState| {
        matches!(
            state,
            SessionState::Completed | SessionState::Failed | SessionState::Cancelled
        )
    };
    if filter.states.is_empty() {
        RunScope::All
    } else if filter.states.iter().all(finished) {
        RunScope::Finished
    } else {
        RunScope::Active
    }
}

fn started(started: &RunStart) -> StartOutcome {
    match started {
        RunStart::Started { session } => StartOutcome::Started {
            run: session.context_id.to_string(),
        },
        RunStart::Refused { fault } => StartOutcome::Refused {
            why: fault_words(fault),
        },
    }
}

#[must_use]
pub fn runs(snapshot: &RunListSnapshot) -> RunsModel {
    RunsModel {
        phase: phase(&snapshot.phase),
        rows: snapshot.runs.iter().map(run_row).collect(),
        has_more: snapshot.has_next_page,
        start_blocked: match &snapshot.start_availability {
            Some(ModeAvailability::Unavailable { reason }) => {
                Some(unavailable_words(reason).to_owned())
            },
            Some(ModeAvailability::Available) | None => None,
        },
        scope: scope(&snapshot.filter),
        starting: snapshot.starting,
        started: snapshot.started.as_ref().map(started),
    }
}

// Why: a start the form asked for is answered on the list's snapshot, so
// the answer is said here and a refusal felt; a started run clears the form
// and pops it, back to the list that shows the outcome.
pub(crate) fn runs_changed(s: &mut PhoneState, snapshot: &RunListSnapshot) {
    let next = runs(snapshot);
    let answered = (s.runs.starting && !next.starting) || next.started != s.runs.started;
    if s.start_draft.asked && answered && !next.starting {
        match &next.started {
            Some(StartOutcome::Refused { why }) => {
                s.platform().haptic(HapticKind::Refused);
                s.announcements.push(why.clone());
            },
            Some(StartOutcome::Started { .. }) => {
                s.announcements.push("The run started.".to_owned());
                s.start_draft = StartDraft::default();
                if s.routes.top() == &Screen::StartRun {
                    s.routes.back();
                }
            },
            None => {},
        }
    }
    s.runs = next;
}

const fn kind_words(kind: &AgUiEventType) -> &'static str {
    match kind {
        AgUiEventType::RunStarted => "Started",
        AgUiEventType::RunFinished => "Finished",
        AgUiEventType::RunError => "Error",
        AgUiEventType::StepStarted | AgUiEventType::StepFinished => "Step",
        AgUiEventType::TextMessageStart
        | AgUiEventType::TextMessageContent
        | AgUiEventType::TextMessageEnd => "Message",
        AgUiEventType::ToolCallStart
        | AgUiEventType::ToolCallArgs
        | AgUiEventType::ToolCallEnd
        | AgUiEventType::ToolCallResult => "Tool",
        AgUiEventType::StateSnapshot
        | AgUiEventType::StateDelta
        | AgUiEventType::MessagesSnapshot => "State",
        AgUiEventType::Custom => "Event",
    }
}

fn event_text(body: &str) -> String {
    let Ok(value) = serde_json::from_str::<Value>(body) else {
        return String::new();
    };
    ["delta", "toolCallName", "message", "stepName", "content"]
        .iter()
        .find_map(|field| find(&value, field))
        .unwrap_or_default()
}

fn find(value: &Value, field: &str) -> Option<String> {
    match value {
        Value::Object(map) => map
            .get(field)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .or_else(|| map.values().find_map(|inner| find(inner, field))),
        _ => None,
    }
}

fn event_line(event: &SessionEvent) -> EventLine {
    EventLine {
        seq: event.seq,
        kind: kind_words(&event.kind).to_owned(),
        text: event_text(&event.body),
        at: of_system(event.at),
    }
}

pub(crate) const fn stream_connection(stream: &StreamPhase) -> Connection {
    match stream {
        StreamPhase::Reconnecting { attempt } => Connection::Reconnecting { attempt: *attempt },
        StreamPhase::Failed {
            fault: fault @ FeatureFault::Network { .. },
        } if is_network(fault) => Connection::Offline,
        _ => Connection::Online,
    }
}

#[must_use]
pub fn run(snapshot: &RunDetailSnapshot) -> RunDetailModel {
    RunDetailModel {
        id: snapshot.context_id.to_string(),
        phase: phase(&snapshot.phase),
        header: snapshot.summary.as_ref().map(run_row),
        events: snapshot.events.iter().map(event_line).collect(),
        outputs: snapshot.outputs.iter().map(event_line).collect(),
        connection: stream_connection(&snapshot.stream),
        finished: snapshot.stream == StreamPhase::Finished,
        cancelling: snapshot.cancelling,
        fault: snapshot.control_fault.as_ref().map(fault_words),
    }
}
