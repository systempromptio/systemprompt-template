//! [`PlansHandle`]: what a host calls to run, retry, revise and answer a
//! plan, and the changes it follows.
//!
//! The plans views lane reads this API; it stays stable. Nothing starts
//! implicitly: `run` and `retry` ask the executor first and answer the refusal
//! (no engine, withheld).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, RwLock};

use systemprompt_device_members::routines::plans::{DecisionHow, PhaseStatus};
use systemprompt_device_members::routines::{DecisionFile, RunExecutor, RunPlace};
use tokio::sync::{broadcast, mpsc};

pub use crate::error::PlansError;
use crate::here::HerePrompt;
use crate::machine::Milestone;
pub use crate::mode::{PlanRunMode, PlanRunScope};
use crate::reason::Reason;
use crate::store::{PlanLocks, read_plan, update_plan};
use crate::verify::{Approval, checks_of, save_approval};
use crate::{decisions, now};

const CHANGES: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlansCommand {
    Run {
        dir: PathBuf,
        mode: PlanRunMode,
        scope: PlanRunScope,
        model: Option<String>,
    },
    Retry {
        dir: PathBuf,
        phase: String,
        model: Option<String>,
    },
    Revise {
        dir: PathBuf,
        text: String,
    },
    Answered {
        dir: PathBuf,
    },
    Finish {
        dir: PathBuf,
        phase: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeKind {
    Phase(PhaseStatus),
    Milestone(Milestone),
    Refused(Reason),
    Revised,
    Answered,
    Stepped,
    Ended,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanChange {
    pub dir: PathBuf,
    pub phase: Option<String>,
    pub kind: ChangeKind,
}

struct Inner {
    executor: RwLock<Option<Arc<dyn RunExecutor>>>,
    here: RwLock<Option<Arc<dyn HerePrompt>>>,
    commands: mpsc::UnboundedSender<PlansCommand>,
    receiver: Mutex<Option<mpsc::UnboundedReceiver<PlansCommand>>>,
    changes: broadcast::Sender<PlanChange>,
    state: RwLock<Option<PathBuf>>,
    locks: Arc<PlanLocks>,
}

#[derive(Clone)]
pub struct PlansHandle {
    inner: Arc<Inner>,
}

impl std::fmt::Debug for PlansHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PlansHandle").finish_non_exhaustive()
    }
}

impl Default for PlansHandle {
    fn default() -> Self {
        let (commands, receiver) = mpsc::unbounded_channel();
        Self {
            inner: Arc::new(Inner {
                executor: RwLock::new(None),
                here: RwLock::new(None),
                commands,
                receiver: Mutex::new(Some(receiver)),
                changes: broadcast::channel(CHANGES).0,
                state: RwLock::new(None),
                locks: Arc::default(),
            }),
        }
    }
}

impl PlansHandle {
    pub fn attach_executor(&self, executor: Arc<dyn RunExecutor>) {
        *self
            .inner
            .executor
            .write()
            .unwrap_or_else(PoisonError::into_inner) = Some(executor);
    }

    pub fn attach_state(&self, state: PathBuf) {
        *self
            .inner
            .state
            .write()
            .unwrap_or_else(PoisonError::into_inner) = Some(state);
    }

    pub fn locks(&self) -> &PlanLocks {
        &self.inner.locks
    }

    pub fn shared_locks(&self) -> Arc<PlanLocks> {
        Arc::clone(&self.inner.locks)
    }

    pub fn executor(&self) -> Option<Arc<dyn RunExecutor>> {
        self.inner
            .executor
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn here(&self) -> Option<Arc<dyn HerePrompt>> {
        self.inner
            .here
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn state_dir(&self) -> Option<PathBuf> {
        self.inner
            .state
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn take_commands(&self) -> Option<mpsc::UnboundedReceiver<PlansCommand>> {
        self.inner
            .receiver
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }

    pub fn changes(&self) -> broadcast::Receiver<PlanChange> {
        self.inner.changes.subscribe()
    }

    pub fn publish(&self, change: PlanChange) {
        // Why: discard-ok: no listener means no window follows the plans.
        let _heard = self.inner.changes.send(change);
    }

    pub async fn available(&self, place: RunPlace) -> Result<(), PlansError> {
        let executor = self.executor().ok_or(PlansError::NoEngine)?;
        executor.available(place).await.map_err(PlansError::of)
    }

    fn send(&self, command: PlansCommand) -> Result<(), PlansError> {
        self.inner.commands.send(command).map_err(|unsent| {
            tracing::warn!(command = ?unsent.0, "the plans runner is not running");
            PlansError::Closed
        })
    }

    pub async fn run(
        &self,
        dir: &Path,
        mode: PlanRunMode,
        model: Option<String>,
    ) -> Result<(), PlansError> {
        self.run_scoped(dir, mode, PlanRunScope::All, model).await
    }

    pub async fn run_scoped(
        &self,
        dir: &Path,
        mode: PlanRunMode,
        scope: PlanRunScope,
        model: Option<String>,
    ) -> Result<(), PlansError> {
        if !read_plan(dir)?.front.is_activated() {
            return Err(PlansError::NotActivated);
        }
        self.available(mode.place()).await?;
        self.send(PlansCommand::Run {
            dir: dir.to_path_buf(),
            mode,
            scope,
            model,
        })
    }

    pub async fn retry(
        &self,
        dir: &Path,
        phase: &str,
        model: Option<String>,
    ) -> Result<(), PlansError> {
        self.available(RunPlace::Local).await?;
        self.send(PlansCommand::Retry {
            dir: dir.to_path_buf(),
            phase: phase.to_owned(),
            model,
        })
    }

    pub async fn revise(&self, dir: &Path, text: &str) -> Result<(), PlansError> {
        self.available(RunPlace::Local).await?;
        self.send(PlansCommand::Revise {
            dir: dir.to_path_buf(),
            text: text.to_owned(),
        })
    }

    pub fn answer(
        &self,
        dir: &Path,
        file: &str,
        text: &str,
        how: DecisionHow,
    ) -> Result<DecisionFile, PlansError> {
        let answered = decisions::answer(self.locks(), dir, file, text, how, &now())?;
        self.publish(PlanChange {
            dir: dir.to_path_buf(),
            phase: None,
            kind: ChangeKind::Answered,
        });
        // Why: a runner that is not running picks the answer up on its next run.
        let _queued = self
            .send(PlansCommand::Answered {
                dir: dir.to_path_buf(),
            })
            .is_ok();
        Ok(answered)
    }

    // Why: activating approves every check the person saw, kept where the
    // agent's edits do not reach.
    pub fn activate(&self, dir: &Path, by: &str) -> Result<(), PlansError> {
        self.approve(dir, by)?;
        let at = now();
        update_plan(self.locks(), dir, |front| {
            if !front.is_activated() {
                front.activated = Some(at.clone());
                front.activated_by = Some(by.to_owned());
            }
        })?;
        Ok(())
    }

    pub fn approve(&self, dir: &Path, by: &str) -> Result<(), PlansError> {
        let plan = read_plan(dir)?;
        let state = self.state_dir().ok_or(PlansError::Closed)?;
        save_approval(
            &state,
            dir,
            &Approval {
                at: now(),
                by: by.to_owned(),
                checks: checks_of(&plan),
            },
        )?;
        Ok(())
    }

    pub fn finish(&self, dir: &Path, phase: &str) -> Result<(), PlansError> {
        self.send(PlansCommand::Finish {
            dir: dir.to_path_buf(),
            phase: phase.to_owned(),
        })
    }
}
