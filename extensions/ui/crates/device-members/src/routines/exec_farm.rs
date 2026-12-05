//! The farm place: a run is a farm task, followed by polling it.
//!
//! [`FarmExecutor`] is the farm as a device run executor of kind `farm`: a
//! started run is a farm task launched on the applied instance's farm with
//! the request's prompt, its parameters as the origin context the farm
//! echoes back.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::fmt;
use std::sync::OnceLock;
use std::time::Duration;

use async_trait::async_trait;
use chrono::Utc;
use serde_json::{Map, Value};
use systemprompt::harness::contract::{RunExecutor, RunExecutorError, RunHandle, RunRequest};
use systemprompt::identifiers::engine::RunExecutorKind;
use systemprompt::routines::model::{
    QuestionId as RunQuestionId, RoutineFailure, RoutineFailureCode, RoutineQuestion,
    RoutineRunState, RunId,
};
use tokio::sync::broadcast;

use super::exec_error::ExecError;
use super::execution::{ExecOrigin, ExecRef, ExecStart, ExecUpdate};
use super::handle::RoutinesHandle;
use crate::routines::farm::{
    FarmAgentId, FarmClient, FarmLaunch, FarmRunEventKind, FarmRunPhase, FarmRunWatch, FarmTask,
};
use crate::task_set::TaskSet;

const QUESTION_PREFIX: &str = "q-";

const FARM_KIND: &str = "farm";

/// Starts runs on the applied instance's farm.
pub struct FarmExecutor {
    kind: RunExecutorKind,
    handle: RoutinesHandle,
}

impl FarmExecutor {
    #[must_use]
    pub fn new(handle: RoutinesHandle) -> Self {
        Self {
            kind: RunExecutorKind::new(FARM_KIND),
            handle,
        }
    }
}

impl fmt::Debug for FarmExecutor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FarmExecutor")
            .field("kind", &self.kind)
            .finish_non_exhaustive()
    }
}

#[async_trait]
impl RunExecutor for FarmExecutor {
    fn kind(&self) -> &RunExecutorKind {
        &self.kind
    }

    async fn start(&self, request: RunRequest) -> Result<RunHandle, RunExecutorError> {
        let farm = self
            .handle
            .farm()
            .map_err(|source| RunExecutorError::Failed {
                kind: self.kind.clone(),
                source: Box::new(source),
            })?;
        let launch = FarmLaunch {
            prompt: Some(request.prompt),
            origin_context: Some(request.parameters),
            gateway_identity: Some("user".to_owned()),
            ..FarmLaunch::default()
        };
        farm.launch(&launch)
            .await
            .map_err(|source| RunExecutorError::Failed {
                kind: self.kind.clone(),
                source: Box::new(source),
            })?;
        Ok(RunHandle {
            context: request.context,
            executor: self.kind.clone(),
        })
    }
}

pub(super) struct Launcher<'a> {
    pub(super) farm: FarmClient,
    pub(super) plan_context: &'a OnceLock<String>,
}

pub(super) async fn start(
    launcher: Launcher<'_>,
    start: &ExecStart,
    updates: broadcast::Sender<ExecUpdate>,
    followers: &TaskSet,
    poll: Duration,
) -> Result<ExecRef, ExecError> {
    let Launcher { farm, plan_context } = launcher;
    let created = match &start.resume {
        Some(ExecRef::Farm(task)) => {
            let parent = farm.task(task).await?;
            farm.reply(&parent, &start.text).await?
        },
        Some(_) => return Err(ExecError::WrongPlace),
        None => {
            farm.launch(&launch_of(start, plan_context.get().map(String::as_str))?)
                .await?
        },
    };
    let task = created.task_id;
    followers.spawn(
        "routines-farm-follow",
        follow(farm, task.clone(), updates, poll),
    );
    Ok(ExecRef::Farm(task))
}

fn launch_of(start: &ExecStart, plan_context: Option<&str>) -> Result<FarmLaunch, ExecError> {
    let agent = start.agent.as_deref().map(FarmAgentId::new);
    let (prompt, input) = match agent {
        Some(_) => (None, Some(start.text.clone())),
        None => (Some(start.text.clone()), None),
    };
    let origin_context = match (&start.origin, plan_context) {
        (None, _) => None,
        (Some(origin), Some(key)) => Some(origin_context(origin, key)),
        (Some(_), None) => return Err(ExecError::Withheld),
    };
    Ok(FarmLaunch {
        prompt,
        agent_id: agent,
        input,
        model: start.model.clone(),
        gateway_identity: Some("user".to_owned()),
        origin_context,
        ..FarmLaunch::default()
    })
}

// JSON: the farm's origin context is an object it echoes back; the plan is
// written under the host's key so a task launched by an earlier build reads
// back the same way.
fn origin_context(origin: &ExecOrigin, plan_context: &str) -> Map<String, Value> {
    let mut map = Map::new();
    map.insert(plan_context.to_owned(), Value::String(origin.plan.clone()));
    if let Some(phase) = &origin.phase {
        map.insert("phase".to_owned(), Value::String(phase.clone()));
    }
    map
}

async fn follow(
    farm: FarmClient,
    task: RunId,
    updates: broadcast::Sender<ExecUpdate>,
    poll: Duration,
) {
    let mut watch = FarmRunWatch::new(Utc::now());
    loop {
        tokio::time::sleep(poll).await;
        let Ok(read) = farm.task(&task).await else {
            continue;
        };
        let Some(event) = watch.observe(read) else {
            continue;
        };
        let run = ExecRef::Farm(task.clone());
        match event.kind {
            FarmRunEventKind::Asked => {
                if let Some(question) = question_of(&event.task) {
                    // Why: discard-ok: no listener means nobody follows the run.
                    let _sent = updates.send(ExecUpdate::Asked { run, question });
                }
            },
            FarmRunEventKind::Finished => {
                let text = farm
                    .result(&task)
                    .await
                    .ok()
                    .and_then(|result| result.summary);
                // Why: discard-ok: no listener means nobody follows the run.
                let _sent = updates.send(ended(run, &event.task, text));
                return;
            },
            FarmRunEventKind::Started | FarmRunEventKind::Changed => {},
        }
    }
}

fn ended(run: ExecRef, task: &FarmTask, text: Option<String>) -> ExecUpdate {
    let state = match task.phase() {
        FarmRunPhase::Succeeded => RoutineRunState::Ok,
        FarmRunPhase::Cancelled => RoutineRunState::Cancelled,
        _ => RoutineRunState::Failed,
    };
    let failure = (state == RoutineRunState::Failed).then(|| RoutineFailure {
        code: RoutineFailureCode::Failed,
        message: task.failure_reason.clone().unwrap_or_default(),
        retryable: true,
        fields: None,
    });
    ExecUpdate::Ended {
        run,
        state,
        text,
        failure,
    }
}

fn question_of(task: &FarmTask) -> Option<RoutineQuestion> {
    let asked = task.question.as_ref()?;
    Some(RoutineQuestion {
        id: RunQuestionId::try_new(format!("{QUESTION_PREFIX}{}", asked.seq)).ok()?,
        text: asked.text.clone(),
        choices: asked.options.clone().unwrap_or_default(),
        expires: None,
    })
}

pub(super) async fn answer(
    farm: &FarmClient,
    task: &RunId,
    question: &RunQuestionId,
    text: &str,
) -> Result<(), ExecError> {
    let seq = question
        .as_str()
        .strip_prefix(QUESTION_PREFIX)
        .and_then(|seq| seq.parse::<u64>().ok())
        .ok_or(ExecError::NoQuestion)?;
    Ok(farm.answer(task, seq, text).await?)
}
