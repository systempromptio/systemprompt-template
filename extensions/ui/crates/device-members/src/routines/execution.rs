//! [`RunExecutor`]: one way to start, follow, answer and stop a run, here on
//! the engine, in the farm, or as a remote session on the instance.
//!
//! [`RoutinesExecutor`] is the routines member's implementation, reached
//! through [`RoutinesHandle::executor`]. Nothing starts on its own: a place is
//! used only when a caller starts a run there, and each place says why it
//! cannot.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use systemprompt::identifiers::ContextId;
use systemprompt::identifiers::engine::SessionId;
use systemprompt::routines::model::{
    QuestionId as RunQuestionId, RoutineFailure, RoutineQuestion, RoutineRunState, RunId,
};
use tokio::sync::{broadcast, watch};

use super::exec_error::ExecError;
use super::exec_remote::RemoteSessions;
use super::handle::RoutinesHandle;
use super::{exec_farm, exec_local, exec_remote};
use crate::routines::farm::FarmClient;
use crate::task_set::TaskSet;

const UPDATES: usize = 64;
pub const EXEC_POLL: Duration = Duration::from_secs(5);

/// Where a run executes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunPlace {
    Local,
    Farm,
    Remote,
}

/// A started run: the engine session, the farm task or the remote context.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ExecRef {
    Local(SessionId),
    Farm(RunId),
    Remote(ContextId),
}

impl ExecRef {
    pub const fn place(&self) -> RunPlace {
        match self {
            Self::Local(_) => RunPlace::Local,
            Self::Farm(_) => RunPlace::Farm,
            Self::Remote(_) => RunPlace::Remote,
        }
    }
}

/// What a run belongs to, echoed back by the farm on its task under the
/// host's plan origin key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecOrigin {
    pub plan: String,
    pub phase: Option<String>,
}

/// What a run is started with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecStart {
    pub place: RunPlace,
    pub directory: PathBuf,
    pub text: String,
    pub agent: Option<String>,
    pub model: Option<String>,
    pub title: String,
    pub origin: Option<ExecOrigin>,
    pub resume: Option<ExecRef>,
}

/// What a started run reports: a question it asks, or its end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecUpdate {
    Asked {
        run: ExecRef,
        question: RoutineQuestion,
    },
    Ended {
        run: ExecRef,
        state: RoutineRunState,
        text: Option<String>,
        failure: Option<RoutineFailure>,
    },
}

/// Starts runs in a place, follows them, answers and stops them.
///
/// Held as `Arc<dyn RunExecutor>`, so it uses `#[async_trait]`.
#[async_trait]
pub trait RunExecutor: Send + Sync {
    async fn available(&self, place: RunPlace) -> Result<(), ExecError>;
    async fn start(&self, start: ExecStart) -> Result<ExecRef, ExecError>;
    fn updates(&self) -> broadcast::Receiver<ExecUpdate>;
    async fn answer(
        &self,
        run: &ExecRef,
        question: &RunQuestionId,
        text: &str,
    ) -> Result<(), ExecError>;
    async fn stop(&self, run: &ExecRef) -> Result<(), ExecError>;
}

pub(crate) struct ExecutionState {
    pub(super) plan_context: OnceLock<String>,
    updates: broadcast::Sender<ExecUpdate>,
    remote: watch::Sender<Option<Arc<dyn RemoteSessions>>>,
    followers: TaskSet,
}

impl Default for ExecutionState {
    fn default() -> Self {
        Self {
            plan_context: OnceLock::new(),
            updates: broadcast::channel(UPDATES).0,
            remote: watch::channel(None).0,
            followers: TaskSet::default(),
        }
    }
}

impl RoutinesHandle {
    pub fn executor(&self) -> Arc<dyn RunExecutor> {
        Arc::new(RoutinesExecutor::new(self.clone()))
    }

    pub fn attach_remote(&self, remote: Arc<dyn RemoteSessions>) {
        self.execution().remote.send_replace(Some(remote));
    }
}

/// The routines member's [`RunExecutor`]: the attached engine, the applied
/// instance's farm and the attached remote sessions client.
#[derive(Clone)]
pub struct RoutinesExecutor {
    handle: RoutinesHandle,
    farm: Option<FarmClient>,
    poll: Duration,
}

impl std::fmt::Debug for RoutinesExecutor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RoutinesExecutor")
            .field("poll", &self.poll)
            .finish_non_exhaustive()
    }
}

impl RoutinesExecutor {
    pub const fn new(handle: RoutinesHandle) -> Self {
        Self {
            handle,
            farm: None,
            poll: EXEC_POLL,
        }
    }

    // Why: a farm other than the applied instance's, as a test or a host
    // with its own transport gives it.
    pub fn with_farm(mut self, farm: FarmClient) -> Self {
        self.farm = Some(farm);
        self
    }

    pub const fn with_poll(mut self, poll: Duration) -> Self {
        self.poll = poll;
        self
    }

    fn farm(&self) -> Result<FarmClient, ExecError> {
        match &self.farm {
            Some(farm) => Ok(farm.clone()),
            None => Ok(self.handle.farm()?),
        }
    }

    fn remote(&self) -> Result<Arc<dyn RemoteSessions>, ExecError> {
        self.handle
            .execution()
            .remote
            .borrow()
            .clone()
            .ok_or(ExecError::Withheld)
    }

    fn followers(&self) -> &TaskSet {
        &self.handle.execution().followers
    }

    fn sender(&self) -> broadcast::Sender<ExecUpdate> {
        self.handle.execution().updates.clone()
    }
}

#[async_trait]
impl RunExecutor for RoutinesExecutor {
    async fn available(&self, place: RunPlace) -> Result<(), ExecError> {
        match place {
            RunPlace::Local => self.handle.engine().map(drop).map_err(ExecError::from),
            RunPlace::Farm => self.farm().map(drop),
            RunPlace::Remote => exec_remote::available(self.remote()?.as_ref()).await,
        }
    }

    async fn start(&self, start: ExecStart) -> Result<ExecRef, ExecError> {
        if start
            .resume
            .as_ref()
            .is_some_and(|resume| resume.place() != start.place)
        {
            return Err(ExecError::WrongPlace);
        }
        match start.place {
            RunPlace::Local => {
                let engine = self.handle.engine()?;
                exec_local::start(engine, &start, self.sender(), self.followers()).await
            },
            RunPlace::Farm => {
                exec_farm::start(
                    exec_farm::Launcher {
                        farm: self.farm()?,
                        plan_context: &self.handle.execution().plan_context,
                    },
                    &start,
                    self.sender(),
                    self.followers(),
                    self.poll,
                )
                .await
            },
            RunPlace::Remote => {
                exec_remote::start(
                    self.remote()?,
                    &start,
                    self.sender(),
                    self.followers(),
                    self.poll,
                )
                .await
            },
        }
    }

    fn updates(&self) -> broadcast::Receiver<ExecUpdate> {
        self.handle.execution().updates.subscribe()
    }

    async fn answer(
        &self,
        run: &ExecRef,
        question: &RunQuestionId,
        text: &str,
    ) -> Result<(), ExecError> {
        match run {
            ExecRef::Local(_) => {
                let engine = self.handle.engine()?;
                if engine.answer(question.as_str(), text) {
                    Ok(())
                } else {
                    Err(ExecError::NoQuestion)
                }
            },
            ExecRef::Farm(task) => exec_farm::answer(&self.farm()?, task, question, text).await,
            ExecRef::Remote(context) => {
                exec_remote::steer(self.remote()?.as_ref(), context, text).await
            },
        }
    }

    async fn stop(&self, run: &ExecRef) -> Result<(), ExecError> {
        match run {
            ExecRef::Local(session) => {
                let engine = self.handle.engine()?;
                // Why: discard-ok: a session already idle has nothing to stop.
                let _stopped = engine.stop(session.as_str());
                Ok(())
            },
            ExecRef::Farm(task) => Ok(self.farm()?.cancel(task).await?),
            ExecRef::Remote(context) => exec_remote::cancel(self.remote()?.as_ref(), context).await,
        }
    }
}
