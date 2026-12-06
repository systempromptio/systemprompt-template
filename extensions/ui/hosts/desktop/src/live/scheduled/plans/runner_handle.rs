//! The plans runner's handle as the panel's [`PlanRunner`]: each press is
//! taken on by the handle on the runtime, and the handle's changes wake the
//! panel with the plan folder they touched.

use std::path::Path;
use std::sync::Arc;

use systemprompt_plans_runner::{
    ChangeKind, PlanRunMode as Place, PlanRunScope, PlansError, PlansHandle,
};
use systemprompt_traits::OwnedTask;
use tokio::runtime::Handle;
use tokio::sync::broadcast::error::RecvError;

use super::runner::{PlanNews, PlanRunMode, PlanRunner, PlanWake, follow};

// Why: called inside the runtime when the services start, which carry the
// runner it returns and with it the task that follows the handle's changes.
pub fn plan_runner(plans: PlansHandle) -> Arc<dyn PlanRunner> {
    let runner = HandleRunner {
        plans,
        runtime: Handle::current(),
    };
    let follower = follow(&runner);
    Arc::new(FollowedRunner {
        runner,
        _follower: follower,
    })
}

#[derive(Debug, Clone)]
pub struct HandleRunner {
    pub plans: PlansHandle,
    pub runtime: Handle,
}

#[derive(Debug)]
struct FollowedRunner {
    runner: HandleRunner,
    _follower: OwnedTask<()>,
}

#[must_use]
pub const fn scope_of(mode: &PlanRunMode) -> PlanRunScope {
    match mode {
        PlanRunMode::Next => PlanRunScope::NextPhase,
        PlanRunMode::All | PlanRunMode::From(_) => PlanRunScope::All,
    }
}

// Why: a local run is the one the window offers; Run next runs the next
// pending phase and stops; running one phase is the handle's retry of that
// phase, with the phase's own model.
impl PlanRunner for HandleRunner {
    fn run(&self, dir: &Path, mode: &PlanRunMode) -> Result<(), PlansError> {
        match mode {
            PlanRunMode::All | PlanRunMode::Next => self.runtime.block_on(self.plans.run_scoped(
                dir,
                Place::Local,
                scope_of(mode),
                None,
            )),
            PlanRunMode::From(phase) => self.runtime.block_on(self.plans.retry(dir, phase, None)),
        }
    }

    fn retry(&self, dir: &Path, phase: &str, model: Option<&str>) -> Result<(), PlansError> {
        self.runtime
            .block_on(self.plans.retry(dir, phase, model.map(str::to_owned)))
    }

    fn revise(&self, dir: &Path, text: &str) -> Result<(), PlansError> {
        self.runtime.block_on(self.plans.revise(dir, text))
    }

    fn approve(&self, dir: &Path, by: &str) -> Result<(), PlansError> {
        self.plans.approve(dir, by)
    }

    fn changes(&self, wake: PlanWake) -> OwnedTask<()> {
        let mut heard = self.plans.changes();
        let standing = self.plans.fault();
        let _entered = self.runtime.enter();
        OwnedTask::spawn("plans changes", async move {
            if let Some(reason) = standing {
                wake(PlanNews::Faulted(reason.code));
            }
            loop {
                match heard.recv().await {
                    Ok(change) => match change.kind {
                        ChangeKind::Faulted(reason) => wake(PlanNews::Faulted(reason.code)),
                        _ => wake(PlanNews::Moved(change.dir)),
                    },
                    Err(RecvError::Lagged(_)) => {},
                    Err(RecvError::Closed) => break,
                }
            }
        })
    }
}

impl PlanRunner for FollowedRunner {
    fn run(&self, dir: &Path, mode: &PlanRunMode) -> Result<(), PlansError> {
        self.runner.run(dir, mode)
    }

    fn retry(&self, dir: &Path, phase: &str, model: Option<&str>) -> Result<(), PlansError> {
        self.runner.retry(dir, phase, model)
    }

    fn revise(&self, dir: &Path, text: &str) -> Result<(), PlansError> {
        self.runner.revise(dir, text)
    }

    fn approve(&self, dir: &Path, by: &str) -> Result<(), PlansError> {
        self.runner.approve(dir, by)
    }

    fn changes(&self, wake: PlanWake) -> OwnedTask<()> {
        self.runner.changes(wake)
    }
}
