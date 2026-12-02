//! The Runs and Schedules destinations' reading of the library: the open
//! run's transcript and header, its outputs, the start sheet and the
//! schedules page, each in the shared views' terms.

use std::collections::BTreeMap;
use std::time::SystemTime;

use chrono::{DateTime, Utc};
use systemprompt_mobile::{
    AgUiEvent, ExecutionMode, FeatureFault, ModeAvailability, ModeUnavailable, RunStart,
    ScheduleOutcome, SchedulePauseReason, ScheduleState, SessionState,
};
use systemprompt_screens::governance::ago;
use systemprompt_screens::session_header::{ChangeSummary, HeaderState, RunPhase, SessionHeader};

use super::PhoneShell;
use super::chat::cause;
use super::chat_model::stream_load;
use super::fold_times::shown;
use super::phase::page_load;
use super::transcript_fold::{ms, run};
use crate::runs::{
    OutputItem, OutputsModel, ScheduleItem, ScheduleNote, SchedulesModel, StartMode, StartModel,
    StartPhase,
};
use crate::transcript::{Source, TranscriptRows};

const ANY_AGENT: &str = "an agent";

fn utc(at: SystemTime) -> DateTime<Utc> {
    DateTime::<Utc>::from(at)
}

/// The agents a run or a schedule can start with: the directory's, else
/// the ones home names.
#[must_use]
pub fn agent_names(shell: &PhoneShell) -> Vec<String> {
    let directory = shell.chat.agents.as_ref().map(|d| &d.agents);
    let home = shell.home.snapshot.as_ref().and_then(|h| h.agents.as_ref());
    directory
        .or(home)
        .map(|agents| agents.iter().map(|a| a.name.clone()).collect())
        .unwrap_or_default()
}

/// Folds the open run's events into its transcript again.
pub fn refold(shell: &mut PhoneShell) {
    let runs = &shell.runs;
    let now = runs.detail_at.unwrap_or(std::time::UNIX_EPOCH);
    let detail = runs.detail.as_ref();
    let agent = detail
        .and_then(|d| d.summary.as_ref())
        .map_or(ANY_AGENT, |s| s.agent.as_str());
    let messages = detail.map_or_else(Vec::new, |d| run(d.context_id.as_str(), agent, &d.events));
    let read = detail.map(|d| (&d.phase, &d.stream));
    let load = stream_load(&runs.opening, read, now);
    let rows = TranscriptRows::build(Source {
        messages: &messages,
        records: &[],
        held: &std::collections::BTreeSet::new(),
        now_ms: ms(now),
        earlier: 0,
    });
    let transcript = &mut shell.runs.transcript;
    transcript.set_rows(rows);
    transcript.load = load;
}

#[must_use]
pub const fn state_words(state: SessionState) -> &'static str {
    match state {
        SessionState::Running => "Running",
        SessionState::AwaitingApproval => "Waiting for approval",
        SessionState::Idle => "Idle",
        SessionState::Offline => "Offline",
        SessionState::Completed => "Finished",
        SessionState::Failed => "Failed: open the run to see why",
        SessionState::Cancelled => "Cancelled",
    }
}

#[must_use]
pub const fn mode_words(mode: ExecutionMode) -> &'static str {
    match mode {
        ExecutionMode::Unrestricted => "Unrestricted",
        ExecutionMode::Sandboxed => "Sandboxed",
        ExecutionMode::Remote => "Remote",
    }
}

/// The session header for the open run: loading until its summary is read.
#[must_use]
pub fn header(shell: &PhoneShell) -> HeaderState {
    let Some(summary) = shell.runs.detail.as_ref().and_then(|d| d.summary.as_ref()) else {
        return HeaderState::Loading;
    };
    let busy = matches!(
        summary.state,
        SessionState::Running | SessionState::AwaitingApproval
    );
    HeaderState::Ready(SessionHeader {
        title: Some(summary.title.trim().to_owned()).filter(|t| !t.is_empty()),
        run: if busy { RunPhase::Busy } else { RunPhase::Idle },
        changes: ChangeSummary::default(),
        reverted: false,
        child: false,
        failed: summary.state == SessionState::Failed,
    })
}

/// The open run's outputs, each named by the tool that returned it.
#[must_use]
pub fn outputs(shell: &PhoneShell) -> OutputsModel {
    let Some(detail) = shell.runs.detail.as_ref() else {
        return OutputsModel::default();
    };
    let now = utc(shell.runs.detail_at.unwrap_or(std::time::UNIX_EPOCH));
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    for event in &detail.events {
        if let Some(AgUiEvent::ToolCallStart { payload, .. }) = event.agui() {
            names.insert(
                payload.tool_call_id.as_str().to_owned(),
                payload.tool_call_name.clone(),
            );
        }
    }
    let outputs = detail
        .outputs
        .iter()
        .filter_map(|event| match event.agui() {
            Some(AgUiEvent::ToolCallResult { payload, .. }) => Some(OutputItem {
                key: event.seq.to_string(),
                tool: names
                    .get(payload.tool_call_id.as_str())
                    .cloned()
                    .unwrap_or_else(|| payload.tool_call_id.as_str().to_owned()),
                body: shown(&payload),
                ago: ago(utc(event.at), now),
            }),
            _ => None,
        })
        .collect::<Vec<_>>();
    let load = page_load(
        &detail.phase,
        shell.runs.detail_at.unwrap_or(std::time::UNIX_EPOCH),
        cause,
    );
    OutputsModel { load, outputs }
}

const fn unavailable(reason: ModeUnavailable) -> &'static str {
    match reason {
        ModeUnavailable::NotOnThisSurface => "The instance does not start runs from a phone.",
        ModeUnavailable::NotEnabledOnThisInstance => {
            "Remote runs are not turned on for this instance."
        },
        ModeUnavailable::NoSandboxBackend => "The instance has nowhere to run them.",
        ModeUnavailable::DisabledByInstance => "The instance has turned remote runs off.",
        ModeUnavailable::DisabledByAdministrator => "An administrator has turned remote runs off.",
    }
}

/// The start sheet, read from the run list and the draft.
#[must_use]
pub fn start(shell: &PhoneShell) -> StartModel {
    let list = shell.runs.list.as_ref();
    let draft = &shell.runs.start;
    let mode = match list.and_then(|l| l.start_availability.as_ref()) {
        None => StartMode::Checking,
        Some(ModeAvailability::Available) => StartMode::Available,
        Some(ModeAvailability::Unavailable { reason }) => StartMode::Unavailable {
            reason: unavailable(*reason).to_owned(),
        },
    };
    let phase = match (list, draft.asked) {
        _ if draft.address_fault => StartPhase::AddressFault,
        (Some(l), true) if l.starting => StartPhase::Starting,
        (Some(l), true) => match &l.started {
            Some(RunStart::Started { session }) => StartPhase::Started {
                title: session.context_id.as_str().to_owned(),
            },
            Some(RunStart::Refused { fault }) => StartPhase::Refused {
                cause: cause(fault).to_owned(),
            },
            None => StartPhase::Starting,
        },
        _ => StartPhase::Editing,
    };
    StartModel {
        agents: agent_names(shell),
        agent: draft.agent,
        mode,
        phase,
    }
}

const fn paused(reason: SchedulePauseReason) -> &'static str {
    match reason {
        SchedulePauseReason::ByOwner => "Paused",
        SchedulePauseReason::RepeatedFailure => "Paused after repeated failures",
    }
}

/// The schedules page, read from the library's schedules and the form.
#[must_use]
pub fn schedules(shell: &PhoneShell) -> SchedulesModel {
    let form = &shell.runs.form;
    let agents = agent_names(shell);
    let Some(snapshot) = shell.runs.schedules.as_ref() else {
        return SchedulesModel {
            form_open: form.open,
            agents,
            agent: form.agent,
            ..SchedulesModel::default()
        };
    };
    let at = shell.runs.schedules_at.unwrap_or(std::time::UNIX_EPOCH);
    let now = utc(at);
    let name_of = |id: &str| {
        snapshot
            .schedules
            .iter()
            .find(|s| s.id.as_str() == id)
            .map_or_else(|| id.to_owned(), |s| s.name.clone())
    };
    let note = snapshot.last_change.as_ref().map(|change| match change {
        ScheduleOutcome::Saved { schedule } => ScheduleNote::Saved {
            name: name_of(schedule.as_str()),
        },
        ScheduleOutcome::Fired { schedule, .. } => ScheduleNote::Fired {
            name: name_of(schedule.as_str()),
        },
        ScheduleOutcome::Refused { fault, .. } => ScheduleNote::Refused {
            cause: refused(fault),
        },
    });
    SchedulesModel {
        load: page_load(&snapshot.phase, at, cause),
        schedules: snapshot
            .schedules
            .iter()
            .map(|s| ScheduleItem {
                key: crate::transcript::RowRef(s.id.as_str().to_owned()),
                name: s.name.clone(),
                agent: s.agent.as_str().to_owned(),
                cadence: s.cadence.cron.clone(),
                paused: match s.state {
                    ScheduleState::Active => None,
                    ScheduleState::Paused { reason } => Some(paused(reason).to_owned()),
                },
                next: s
                    .next_fire_at
                    .map(|at| at.format("%-d %b %H:%M UTC").to_string()),
                last: s.last_fired_at.map(|at| ago(at, now)),
                changing: snapshot.changing.iter().flatten().any(|id| id == &s.id),
            })
            .collect(),
        note,
        form_open: form.open,
        creating: snapshot.changing.iter().any(Option::is_none),
        agents,
        agent: form.agent,
    }
}

fn refused(fault: &FeatureFault) -> String {
    cause(fault).to_owned()
}
