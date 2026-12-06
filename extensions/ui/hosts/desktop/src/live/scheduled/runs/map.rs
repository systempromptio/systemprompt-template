//! Farm tasks as the runs views' rows and facts.

use chrono::{DateTime, Utc};
use systemprompt_device_members::routines::farm::{FarmRunPhase, FarmTask, FarmTaskState};
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::governance::ago;
use systemprompt_routines::model::RoutineConversation;
use systemprompt_routines::store::{StoredRoutines, StoredRun};
use systemprompt_ui_views::scheduled::runs::{
    RunConversation, RunEntry, RunFacts, RunQuestion, RunTrigger, ScheduledRunRow,
    ScheduledRunState,
};
use systemprompt_ui_views::transcript::RowRef;

use super::RunRead;

#[must_use]
pub const fn state_of(task: &FarmTask) -> ScheduledRunState {
    match (task.phase(), &task.state) {
        (FarmRunPhase::Queued, _) => ScheduledRunState::Queued,
        (FarmRunPhase::Asking, _) => ScheduledRunState::Asking,
        (FarmRunPhase::Running, _) => ScheduledRunState::Running,
        (FarmRunPhase::Succeeded, _) => ScheduledRunState::Done,
        (FarmRunPhase::Cancelled, _) => ScheduledRunState::Cancelled,
        (FarmRunPhase::Failed, FarmTaskState::Expired) => ScheduledRunState::Missed,
        (FarmRunPhase::Failed, _) => ScheduledRunState::Failed,
    }
}

fn trigger_of(task: &FarmTask) -> RunTrigger {
    match task.trigger.as_deref() {
        Some("schedule") => RunTrigger::Schedule,
        Some("catch_up" | "catchup") => RunTrigger::CatchUp,
        Some("once") => RunTrigger::Once,
        Some("event") => RunTrigger::Event,
        Some("retry") => RunTrigger::Retry,
        _ => RunTrigger::Manual,
    }
}

fn routine_of(task: &FarmTask) -> Option<String> {
    let context = task.origin_context.as_ref()?;
    ["routineName", "routine"]
        .iter()
        .find_map(|key| context.get(*key).and_then(|v| v.as_str()))
        .map(str::to_owned)
}

fn title_of(task: &FarmTask) -> String {
    task.prompt
        .as_deref()
        .and_then(|prompt| prompt.lines().find(|line| !line.trim().is_empty()))
        .map_or_else(
            || task.task_id.as_str().to_owned(),
            |line| line.trim().to_owned(),
        )
}

fn took(task: &FarmTask) -> Option<u64> {
    let (start, end) = (task.started_at?, task.finished_at?);
    u64::try_from((end - start).num_seconds()).ok()
}

#[must_use]
pub fn row_of(task: &FarmTask, now: DateTime<Utc>) -> ScheduledRunRow {
    ScheduledRunRow {
        key: RowRef(task.task_id.as_str().to_owned()),
        title: title_of(task),
        routine: routine_of(task),
        state: state_of(task),
        trigger: trigger_of(task),
        attempt: None,
        started: task.started_at.or(task.created_at).map(|at| ago(at, now)),
        took_seconds: took(task),
        reason: task.failure_reason.clone(),
        unread: task.is_unread(),
    }
}

fn question_of(task: &FarmTask) -> Option<RunQuestion> {
    let asked = task.question.as_ref()?;
    (task.phase() == FarmRunPhase::Asking).then(|| RunQuestion {
        id: RowRef(asked.seq.to_string()),
        text: asked.text.clone(),
        choices: asked.options.clone().unwrap_or_default(),
    })
}

fn log_of(read: &RunRead) -> Option<String> {
    let lines: Vec<String> = read
        .transcript
        .iter()
        .map(|message| format!("{}: {}", message.role, message.text))
        .collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

#[must_use]
pub fn facts_of(read: &RunRead, now: DateTime<Utc>) -> RunFacts {
    let task = &read.task;
    let going = task.phase().is_going();
    RunFacts {
        row: row_of(task, now),
        result: read.summary.clone(),
        log: log_of(read),
        turns: u32::try_from(read.transcript.len()).ok().filter(|n| *n > 0),
        cost: None,
        question: question_of(task),
        conversation: if task.session_ref.is_some() {
            RunConversation::Chat
        } else {
            RunConversation::ReadOnly
        },
        can_cancel: going,
        can_rerun: !going && task.prompt.is_some(),
        can_reply: !going && task.resumable != Some(false),
    }
}

// Why: a run the runner began on this device is read in its own session.
#[must_use]
pub fn session_of(run: &StoredRun) -> Option<SessionId> {
    match run.conversation.as_ref()? {
        RoutineConversation::Session { session, .. } => SessionId::parse(session).ok(),
        RoutineConversation::Transcript
        | RoutineConversation::External { .. }
        | RoutineConversation::None => None,
    }
}

#[must_use]
pub fn local_session(store: Option<&StoredRoutines>, at: &RowRef) -> Option<SessionId> {
    store?
        .runs
        .iter()
        .find(|run| run.id.as_str() == at.0)
        .and_then(session_of)
}

#[must_use]
pub fn entry_of(task: &FarmTask) -> RunEntry {
    RunEntry {
        key: RowRef(task.task_id.as_str().to_owned()),
        at: task
            .created_at
            .or(task.started_at)
            .map(|at| at.timestamp_millis()),
        unread: task.is_unread(),
    }
}
