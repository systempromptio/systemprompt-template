//! A farm task as the routine run it is.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt::routines::model::{
    BackendId, OpenFields, QuestionId, RoutineConversation, RoutineQuestion, RoutineRef,
    RoutineRun, RoutineRunState, RoutineRunTrigger, RunRef,
};

use super::wire::{FarmTask, FarmTaskState};

pub const FARM_BACKEND: &str = "farm";

const TITLE_LENGTH: usize = 80;

pub fn run_of(
    task: &FarmTask,
    backend: &BackendId,
    routine: Option<RoutineRef>,
    trigger: RoutineRunTrigger,
    routine_context: &str,
) -> RoutineRun {
    let state = state_of(&task.state);
    let question = (state == RoutineRunState::Running)
        .then_some(task.question.as_ref())
        .flatten()
        .and_then(|asked| {
            Some(RoutineQuestion {
                id: QuestionId::try_new(format!("q-{}", asked.seq)).ok()?,
                text: asked.text.clone(),
                choices: asked.options.clone().unwrap_or_default(),
                expires: None,
            })
        });
    let reason = if question.is_some() {
        Some("question".to_owned())
    } else {
        task.failure_reason.clone()
    };
    let unread = question.is_some() || (state.finished() && task.viewed == Some(false));
    RoutineRun {
        reference: RunRef {
            backend: backend.clone(),
            id: task.task_id.clone(),
        },
        routine: routine.or_else(|| linked_routine(task, backend, routine_context)),
        state,
        reason,
        trigger,
        due: None,
        event: None,
        attempt: None,
        started: task.started_at.map(|at| at.timestamp_millis()),
        finished: task.finished_at.map(|at| at.timestamp_millis()),
        title: title_of(task),
        summary: None,
        cost: None,
        unread,
        question,
        conversation: RoutineConversation::Transcript,
        extra: OpenFields::new(),
    }
}

const fn state_of(state: &FarmTaskState) -> RoutineRunState {
    match state {
        FarmTaskState::Pending | FarmTaskState::Queued => RoutineRunState::Queued,
        FarmTaskState::Succeeded => RoutineRunState::Ok,
        FarmTaskState::Failed | FarmTaskState::Expired => RoutineRunState::Failed,
        FarmTaskState::Cancelled => RoutineRunState::Cancelled,
        FarmTaskState::Running | FarmTaskState::Other(_) => RoutineRunState::Running,
    }
}

fn linked_routine(
    task: &FarmTask,
    backend: &BackendId,
    routine_context: &str,
) -> Option<RoutineRef> {
    let id = task
        .origin_context
        .as_ref()?
        .get(routine_context)?
        .as_str()?;
    Some(RoutineRef {
        backend: backend.clone(),
        id: systemprompt::routines::model::RoutineId::try_new(id).ok()?,
    })
}

fn title_of(task: &FarmTask) -> String {
    if let Some(agent) = &task.agent_id {
        return agent.as_str().to_owned();
    }
    task.prompt
        .as_deref()
        .and_then(|prompt| prompt.lines().next())
        .map(|line| line.chars().take(TITLE_LENGTH).collect())
        .unwrap_or_default()
}
