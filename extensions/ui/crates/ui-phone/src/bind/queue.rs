//! The runs: the list, the start form's answer and one run's log.

// JSON: a session event's body is the AG-UI payload as the instance sent it;
// its shape varies by event type, so the line's text is searched for by field.
use serde_json::Value;
use systemprompt_mobile::{
    FeatureFault, RunDetailSnapshot, RunFilter, RunListSnapshot, RunStart, SessionEvent,
    StreamPhase,
};
use systemprompt_models::agui::AgUiEventType;
use systemprompt_models::sessions::{
    ExecutionMode, ModeAvailability, ModeUnavailable, SessionState, SessionSummary,
};

use systemprompt_ui_components::locale::{Catalogue, Locale};
use super::faults::FaultWords as F;
use super::words::{fault_words, is_network, phase};
use crate::clock::of_system;
use crate::model::{
    Connection, EventLine, RunDetailModel, RunRow, RunScope, RunsModel, StartDraft, StartOutcome,
    Tone,
};
use crate::platform::HapticKind;
use crate::route::Screen;
use crate::state::PhoneState;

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
        id: summary.context_id.clone(),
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

const fn unavailable(reason: &ModeUnavailable) -> F {
    match reason {
        ModeUnavailable::NotOnThisSurface => F::RunsNotOnPhone,
        ModeUnavailable::NotEnabledOnThisInstance => F::RemoteNotEnabled,
        ModeUnavailable::NoSandboxBackend => F::NoSandbox,
        ModeUnavailable::DisabledByInstance => F::RemoteOffByInstance,
        ModeUnavailable::DisabledByAdministrator => F::RemoteOffByAdmin,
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

fn started(locale: Locale, started: &RunStart) -> StartOutcome {
    match started {
        RunStart::Started { session } => StartOutcome::Started {
            run: session.context_id.clone(),
        },
        RunStart::Refused { fault } => StartOutcome::Refused {
            why: fault_words(locale, fault),
        },
    }
}

#[must_use]
pub fn runs(locale: Locale, snapshot: &RunListSnapshot) -> RunsModel {
    RunsModel {
        phase: phase(locale, &snapshot.phase),
        rows: snapshot.runs.iter().map(run_row).collect(),
        has_more: snapshot.has_next_page,
        start_blocked: match &snapshot.start_availability {
            Some(ModeAvailability::Unavailable { reason }) => {
                Some(unavailable(reason).text(locale).to_owned())
            },
            Some(ModeAvailability::Available) | None => None,
        },
        scope: scope(&snapshot.filter),
        starting: snapshot.starting,
        started: snapshot
            .started
            .as_ref()
            .map(|start| started(locale, start)),
    }
}

// Why: a start the form asked for is answered on the list's snapshot, so
// the answer is said here and a refusal felt; a started run clears the form
// and pops it, back to the list that shows the outcome.
pub(crate) fn runs_changed(s: &mut PhoneState, snapshot: &RunListSnapshot) {
    let next = runs(s.locale, snapshot);
    let answered = (s.runs.starting && !next.starting) || next.started != s.runs.started;
    if s.start_draft.asked && answered && !next.starting {
        match &next.started {
            Some(StartOutcome::Refused { why }) => {
                s.platform().haptic(HapticKind::Refused);
                s.announcements.push(why.clone());
            },
            Some(StartOutcome::Started { .. }) => {
                s.announcements
                    .push(F::RunStarted.text(s.locale).to_owned());
                s.start_draft = StartDraft::default();
                if s.routes.top() == &Screen::StartRun {
                    s.routes.back();
                }
            },
            None => {},
        }
    }
    s.runs = next;
    super::chat::hear(s);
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
pub fn run(locale: Locale, snapshot: &RunDetailSnapshot) -> RunDetailModel {
    RunDetailModel {
        id: Some(snapshot.context_id.clone()),
        phase: phase(locale, &snapshot.phase),
        header: snapshot.summary.as_ref().map(run_row),
        events: snapshot.events.iter().map(event_line).collect(),
        outputs: snapshot.outputs.iter().map(event_line).collect(),
        connection: stream_connection(&snapshot.stream),
        finished: snapshot.stream == StreamPhase::Finished,
        cancelling: snapshot.cancelling,
        fault: snapshot
            .control_fault
            .as_ref()
            .map(|fault| fault_words(locale, fault)),
    }
}
