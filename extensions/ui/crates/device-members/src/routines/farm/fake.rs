//! [`FakeFarm`]: an in-memory farm that answers the run tools as the farm does.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use systemprompt::routines::model::RunId;

use super::error::FarmError;
use super::transport::{FarmArguments, FarmTransport, carries_secret};
use super::wire::{
    FarmFault, FarmLaunch, FarmLaunched, FarmQuestion, FarmTask, FarmTaskPage, FarmTaskState,
    FarmTranscriptMessage, FarmTranscriptPage,
};

/// An in-memory farm: launched tasks, their transcripts, and refusals set by a
/// test.
#[derive(Debug)]
pub struct FakeFarm {
    state: Mutex<FakeFarmState>,
}

#[derive(Debug, Default)]
pub(super) struct FakeFarmState {
    clock: DateTime<Utc>,
    next: u64,
    tasks: Vec<FarmTask>,
    transcripts: HashMap<RunId, Vec<FarmTranscriptMessage>>,
    refusals: HashMap<&'static str, FarmFault>,
    offline: bool,
    calls: Vec<&'static str>,
}

#[derive(Deserialize)]
struct FakeTaskArgs {
    task_id: RunId,
}

#[derive(Deserialize)]
pub(super) struct FakeAnswerArgs {
    pub(super) task_id: RunId,
    pub(super) seq: u64,
}

#[derive(Deserialize)]
struct FakeListArgs {
    #[serde(default)]
    updated_since: Option<DateTime<Utc>>,
    #[serde(default)]
    limit: Option<usize>,
    #[serde(default)]
    cursor: Option<String>,
}

impl FakeFarm {
    pub fn new(clock: DateTime<Utc>) -> Self {
        Self {
            state: Mutex::new(FakeFarmState {
                clock,
                ..FakeFarmState::default()
            }),
        }
    }

    fn state(&self) -> MutexGuard<'_, FakeFarmState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn refuse(&self, tool: &'static str, fault: FarmFault) {
        self.state().refusals.insert(tool, fault);
    }

    pub fn set_offline(&self, offline: bool) {
        self.state().offline = offline;
    }

    pub fn calls(&self) -> Vec<&'static str> {
        self.state().calls.clone()
    }

    pub fn advance(&self, task: &RunId, to: FarmTaskState) {
        self.state().touch(task, |found| found.state = to);
    }

    pub fn ask(&self, task: &RunId, text: &str, options: Option<Vec<String>>) {
        self.state().touch(task, |found| {
            let seq = found.question.as_ref().map_or(1, |asked| asked.seq + 1);
            found.state = FarmTaskState::Running;
            found.question = Some(FarmQuestion {
                seq,
                text: text.to_owned(),
                options,
            });
        });
    }

    pub fn say(&self, task: &RunId, message: FarmTranscriptMessage) {
        self.state()
            .transcripts
            .entry(task.clone())
            .or_default()
            .push(message);
    }
}

#[async_trait]
impl FarmTransport for FakeFarm {
    async fn call(
        &self,
        tool: &'static str,
        arguments: FarmArguments,
    ) -> Result<FarmArguments, FarmError> {
        if carries_secret(&arguments) {
            return Err(FarmError::SecretArgument);
        }
        let mut state = self.state();
        state.calls.push(tool);
        if state.offline {
            return Err(FarmError::Unreachable {
                cause: super::error::UnreachableCause::Network,
            });
        }
        if let Some(fault) = state.refusals.get(tool) {
            return Err(FarmError::from_fault(fault));
        }
        state.dispatch(tool, arguments)
    }
}

impl FakeFarmState {
    fn dispatch(
        &mut self,
        tool: &'static str,
        arguments: FarmArguments,
    ) -> Result<FarmArguments, FarmError> {
        match tool {
            "farm_launch_task" => encode(&self.launch(parse(arguments)?)?),
            "farm_list_tasks" => encode(&self.list(&parse(arguments)?)),
            "farm_get_task" => encode(self.find(&parse::<FakeTaskArgs>(arguments)?.task_id)?),
            "farm_get_task_transcript" => {
                let task = parse::<FakeTaskArgs>(arguments)?.task_id;
                self.find(&task)?;
                encode(&FarmTranscriptPage {
                    messages: self.transcripts.get(&task).cloned().unwrap_or_default(),
                    next_cursor: None,
                    complete: true,
                })
            },
            "farm_get_task_result" => self.result(&parse::<FakeTaskArgs>(arguments)?.task_id),
            "farm_cancel_task" => self.cancel(&parse::<FakeTaskArgs>(arguments)?.task_id),
            "farm_answer_task" => self.answer(&parse(arguments)?),
            "farm_mark_task_viewed" => {
                let task = parse::<FakeTaskArgs>(arguments)?.task_id;
                self.find(&task)?;
                self.touch(&task, |found| found.viewed = Some(true));
                Ok(FarmArguments::new())
            },
            _ => Err(fault("tool_unknown")),
        }
    }

    fn launch(&mut self, launch: FarmLaunch) -> Result<FarmLaunched, FarmError> {
        self.next += 1;
        self.clock += Duration::seconds(1);
        let task_id = RunId::try_new(format!("task-{}", self.next))
            .map_err(|_empty| fault("task_id_invalid"))?;
        self.tasks.push(FarmTask {
            task_id: task_id.clone(),
            state: FarmTaskState::Queued,
            failure_reason: None,
            trigger: None,
            origin: Some("api".to_owned()),
            origin_context: launch.origin_context,
            agent_id: launch.agent_id,
            prompt: launch.prompt,
            question: None,
            viewed: Some(false),
            session_ref: Some(format!("session-{}", self.next)),
            resumable: Some(true),
            workspace: launch.workspace,
            usage: None,
            created_at: Some(self.clock),
            started_at: None,
            finished_at: None,
            updated_at: Some(self.clock),
        });
        Ok(FarmLaunched {
            task_id,
            state: Some(FarmTaskState::Queued),
        })
    }

    fn list(&self, args: &FakeListArgs) -> FarmTaskPage {
        let start = args
            .cursor
            .as_deref()
            .and_then(|cursor| cursor.parse().ok())
            .unwrap_or(0);
        let limit = args.limit.unwrap_or(100).max(1);
        let matching: Vec<&FarmTask> = self
            .tasks
            .iter()
            .filter(|task| match (args.updated_since, task.updated_at) {
                (Some(since), Some(at)) => at >= since,
                _ => true,
            })
            .collect();
        let end = (start + limit).min(matching.len());
        FarmTaskPage {
            items: matching
                .get(start..end)
                .unwrap_or_default()
                .iter()
                .map(|task| (*task).clone())
                .collect(),
            next_cursor: (end < matching.len()).then(|| end.to_string()),
        }
    }

    pub(super) fn find(&self, task: &RunId) -> Result<&FarmTask, FarmError> {
        self.tasks
            .iter()
            .find(|found| &found.task_id == task)
            .ok_or_else(|| fault("task_not_found"))
    }

    pub(super) fn touch(&mut self, task: &RunId, change: impl FnOnce(&mut FarmTask)) {
        self.clock += Duration::seconds(1);
        let clock = self.clock;
        if let Some(found) = self.tasks.iter_mut().find(|found| &found.task_id == task) {
            change(found);
            found.updated_at = Some(clock);
            if !found.phase().is_going() {
                found.finished_at = Some(clock);
            }
        }
    }
}

pub(super) fn fault(code: &str) -> FarmError {
    FarmError::from_fault(&FarmFault {
        code: code.to_owned(),
        message: code.replace('_', " "),
        retryable: None,
        details: None,
    })
}

fn parse<T: DeserializeOwned>(arguments: FarmArguments) -> Result<T, FarmError> {
    serde_json::from_value(serde_json::Value::Object(arguments))
        .map_err(|_unreadable| fault("arguments_invalid"))
}

pub(super) fn encode<T: serde::Serialize>(value: &T) -> Result<FarmArguments, FarmError> {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::Object(map)) => Ok(map),
        _ => Err(FarmError::Protocol {
            what: "the fake's answer is not an object",
        }),
    }
}
