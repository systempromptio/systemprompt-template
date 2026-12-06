//! The plans runner's handle as the panel's [`PlanRunner`]: each press is
//! taken on by the handle on the runtime, and the handle's changes wake the
//! panel with the plan folder they touched.

use std::path::Path;
use std::sync::Arc;

use systemprompt_plans_runner::{PlanRunMode as Place, PlanRunScope, PlansError, PlansHandle};
use tokio::runtime::Handle;
use tokio::sync::broadcast::error::RecvError;

use super::runner::{PlanRunMode, PlanRunner, PlanWake, install};

// Why: called once inside the runtime when the services start; a second
// start in one process keeps the first runner.
pub fn install_handle(plans: PlansHandle) {
    // Why: discard-ok: false only when a runner is already in.
    let _installed = install(Arc::new(HandleRunner {
        plans,
        runtime: Handle::current(),
    }));
}

#[derive(Debug, Clone)]
pub struct HandleRunner {
    pub plans: PlansHandle,
    pub runtime: Handle,
}

fn said(error: &PlansError) -> String {
    error.code().to_owned()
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
    fn run(&self, dir: &Path, mode: &PlanRunMode) -> Result<(), String> {
        let taken = match mode {
            PlanRunMode::All | PlanRunMode::Next => self.runtime.block_on(self.plans.run_scoped(
                dir,
                Place::Local,
                scope_of(mode),
                None,
            )),
            PlanRunMode::From(phase) => self.runtime.block_on(self.plans.retry(dir, phase, None)),
        };
        taken.map_err(|error| said(&error))
    }

    fn retry(&self, dir: &Path, phase: &str, model: Option<&str>) -> Result<(), String> {
        self.runtime
            .block_on(self.plans.retry(dir, phase, model.map(str::to_owned)))
            .map_err(|error| said(&error))
    }

    fn revise(&self, dir: &Path, text: &str) -> Result<(), String> {
        self.runtime
            .block_on(self.plans.revise(dir, text))
            .map_err(|error| said(&error))
    }

    fn approve(&self, dir: &Path, by: &str) -> Result<(), String> {
        self.plans.approve(dir, by).map_err(|error| said(&error))
    }

    fn changes(&self, wake: PlanWake) {
        let mut heard = self.plans.changes();
        self.runtime.spawn(async move {
            loop {
                match heard.recv().await {
                    Ok(change) => wake(change.dir),
                    Err(RecvError::Lagged(_)) => {},
                    Err(RecvError::Closed) => break,
                }
            }
        });
    }
}
