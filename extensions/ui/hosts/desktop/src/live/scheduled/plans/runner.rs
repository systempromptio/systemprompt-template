//! The seam to the plan runner: what the plans panel asks of it (run a
//! plan, retry a phase with a model, revise a plan) and the changes it makes
//! to a plan's files, read again and redrawn.
//!
//! The plans runner's handle (`PlansHandle`, fetched with
//! `shared(&context, "plans")`) implements [`PlanRunner`] and is put in once
//! with [`install`]; until then every press that needs it is answered
//! Withheld.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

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

/// A change to one plan's folder, named by the folder.
pub type PlanWake = Box<dyn Fn(PathBuf) + Send + Sync>;

/// What the panel asks of the plan runner. Each call blocks until the runner
/// has taken the work on (not until the work ends); its error is the
/// runner's reason, said next to the press.
pub trait PlanRunner: Send + Sync {
    fn run(&self, dir: &Path, mode: &PlanRunMode) -> Result<(), String>;
    fn retry(&self, dir: &Path, phase: &str, model: Option<&str>) -> Result<(), String>;
    fn revise(&self, dir: &Path, text: &str) -> Result<(), String>;
    fn changes(&self, wake: PlanWake);
    // Why: a runner that keeps no approvals answers the press Withheld.
    fn approve(&self, _dir: &Path, _by: &str) -> Result<(), String> {
        Err(systemprompt_plans_runner::reason::code::WITHHELD.to_owned())
    }
}

impl fmt::Debug for dyn PlanRunner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PlanRunner")
    }
}

static RUNNER: OnceLock<Arc<dyn PlanRunner>> = OnceLock::new();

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

/// Puts the plan runner in, once; false when one is already in.
pub fn install(runner: Arc<dyn PlanRunner>) -> bool {
    if RUNNER.set(runner).is_err() {
        return false;
    }
    if let Some(runner) = RUNNER.get() {
        runner.changes(Box::new(|dir| moved(&dir)));
    }
    true
}

#[must_use]
pub fn installed() -> Option<Arc<dyn PlanRunner>> {
    RUNNER.get().cloned()
}
