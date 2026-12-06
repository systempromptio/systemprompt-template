//! The seam to the plan runner: what the plans panel asks of it (run a
//! plan, retry a phase with a model, revise a plan) and the changes it makes
//! to a plan's files, read again and redrawn.
//!
//! The plans runner's handle (`PlansHandle`, fetched with
//! `shared(&context, "plans")`) implements [`PlanRunner`]; the services
//! build it once and carry it, and a press made before they are up is
//! answered Withheld.

use std::fmt;
use std::path::{Path, PathBuf};

use systemprompt_plans_runner::PlansError;
use systemprompt_traits::OwnedTask;

use super::super::super::Event;
use super::super::super::runner::link;
use super::super::desks::DesksEvent;
use super::PlansEvent;
use super::files::read_plan;

/// How much of a plan a run takes on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanRunMode {
    All,
    Next,
    From(String),
}

/// What the runner tells the panel: a plan folder it changed, or a fault of
/// its own, by the code the panel says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanNews {
    Moved(PathBuf),
    Faulted(String),
}

pub type PlanWake = Box<dyn Fn(PlanNews) + Send + Sync>;

/// What the panel asks of the plan runner. Each call blocks until the runner
/// has taken the work on (not until the work ends); its error is the
/// runner's reason, said next to the press.
pub trait PlanRunner: Send + Sync {
    fn run(&self, dir: &Path, mode: &PlanRunMode) -> Result<(), PlansError>;
    fn retry(&self, dir: &Path, phase: &str, model: Option<&str>) -> Result<(), PlansError>;
    fn revise(&self, dir: &Path, text: &str) -> Result<(), PlansError>;
    fn changes(&self, wake: PlanWake) -> OwnedTask<()>;
    // Why: a runner that keeps no approvals answers the press Withheld.
    fn approve(&self, _dir: &Path, _by: &str) -> Result<(), PlansError> {
        Err(PlansError::Withheld)
    }
}

impl fmt::Debug for dyn PlanRunner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PlanRunner")
    }
}

// Why: a plan the runner changed is read again off the window's thread and
// posted, so the panel and the dock redraw from its files.
fn moved(dir: &Path) {
    let Some(link) = link() else {
        return;
    };
    match read_plan(dir) {
        Ok(read) => link.post(Event::Desks(DesksEvent::Plans(PlansEvent::Moved(
            Box::new(read),
        )))),
        Err(error) => {
            tracing::warn!(%error, dir = %dir.display(), "a changed plan could not be read");
        },
    }
}

fn faulted(code: String) {
    if let Some(link) = link() {
        link.post(Event::Desks(DesksEvent::Plans(PlansEvent::Faulted(code))));
    }
}

pub(super) fn follow(runner: &dyn PlanRunner) -> OwnedTask<()> {
    runner.changes(Box::new(|news| match news {
        PlanNews::Moved(dir) => moved(&dir),
        PlanNews::Faulted(code) => faulted(code),
    }))
}
