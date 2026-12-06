//! The only reader and writer of a plan folder (a port of `DynWork`'s
//! store.ts).
//!
//! It reads the whole folder each time, writes one file at a time through a
//! temporary renamed over the target, and serialises a plan's writes with a
//! lock in this process. A frontmatter that does not parse is a `PlanError`
//! naming the file, the line and the column, and that plan is never run; the
//! list still loads the others.

mod activity;
mod write;

use std::fs;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use systemprompt_device_members::routines::plans::{
    PhaseFront, PhaseStatus, PlanFacts, PlanFront, PlanState, plan_state, split_front,
};
use systemprompt_device_members::routines::{DecisionFile, read_decisions};

pub use activity::{ACTIVITY_FILE, append_activity};
pub use write::{
    BLOCKED_MARK, NewPlan, PlanLocks, append_result, create_plan, remove_phase, update_phase,
    update_plan, write_atomic, write_body, write_phase, write_result,
};

pub const PLAN_FILE: &str = "plan.md";
pub const GOAL_FILE: &str = "goal.md";
pub const PHASE_FILE: &str = "phase.md";
pub const RESULT_FILE: &str = "result.md";
pub const PHASES: &str = "phases";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanErrorKind {
    Io,
    NoFront,
    Yaml,
    Unknown,
}

impl PlanErrorKind {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Io => "io",
            Self::NoFront => "noFront",
            Self::Yaml => "yaml",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{}: {} at {:?}:{:?}", .file.display(), .kind.code(), .line, .column)]
pub struct PlanError {
    pub file: PathBuf,
    pub kind: PlanErrorKind,
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub detail: String,
}

impl PlanError {
    pub fn new(file: &Path, kind: PlanErrorKind, detail: &(impl ToString + ?Sized)) -> Self {
        Self {
            file: file.to_path_buf(),
            kind,
            line: None,
            column: None,
            detail: detail.to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phase {
    pub id: String,
    pub number: String,
    pub front: PhaseFront,
    pub body: String,
    pub result: Option<String>,
}

impl Phase {
    pub fn named(&self, key: &str) -> bool {
        key == self.id || key == self.number
    }

    pub fn status(&self) -> PhaseStatus {
        self.front.status.unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub dir: PathBuf,
    pub front: PlanFront,
    pub body: String,
    pub phases: Vec<Phase>,
    pub decisions: Vec<DecisionFile>,
}

impl Plan {
    pub fn state(&self) -> PlanState {
        let phases: Vec<(String, PhaseStatus)> = self
            .phases
            .iter()
            .map(|phase| (phase.number.clone(), phase.status()))
            .collect();
        let decisions: Vec<_> = self
            .decisions
            .iter()
            .map(|file| file.front.clone())
            .collect();
        plan_state(PlanFacts {
            front: &self.front,
            phases: &phases,
            decisions: &decisions,
        })
    }

    pub fn phase(&self, key: &str) -> Option<&Phase> {
        self.phases.iter().find(|phase| phase.named(key))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlanList {
    pub plans: Vec<Plan>,
    pub errors: Vec<PlanError>,
}

// Why: the front starts on the line after the opening fence, so a YAML
// position is one line further down in the file.
pub fn read_front<T: DeserializeOwned>(file: &Path) -> Result<(T, String), PlanError> {
    let text = fs::read_to_string(file)
        .map_err(|error| PlanError::new(file, PlanErrorKind::Io, &error))?;
    parse_front(file, &text)
}

pub fn parse_front<T: DeserializeOwned>(file: &Path, text: &str) -> Result<(T, String), PlanError> {
    let (front, body) =
        split_front(text).ok_or_else(|| PlanError::new(file, PlanErrorKind::NoFront, ""))?;
    match serde_yaml::from_str(front) {
        Ok(value) => Ok((value, body.to_owned())),
        Err(error) => {
            let mut wrong = PlanError::new(file, PlanErrorKind::Yaml, &error);
            if let Some(at) = error.location() {
                wrong.line = Some(at.line() + 1);
                wrong.column = Some(at.column());
            }
            Err(wrong)
        },
    }
}

fn number_of(folder: &str) -> String {
    folder.split('-').next().unwrap_or(folder).to_owned()
}

fn read_result(file: &Path) -> Result<Option<String>, PlanError> {
    match fs::read_to_string(file) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(PlanError::new(file, PlanErrorKind::Io, &error)),
    }
}

pub fn read_plan(dir: &Path) -> Result<Plan, PlanError> {
    let (front, body): (PlanFront, String) = read_front(&dir.join(PLAN_FILE))?;
    let mut phases = Vec::new();
    let folder = dir.join(PHASES);
    if let Ok(entries) = fs::read_dir(&folder) {
        let mut names: Vec<String> = entries
            .filter_map(Result::ok)
            .filter(|entry| entry.path().join(PHASE_FILE).is_file())
            .filter_map(|entry| entry.file_name().to_str().map(str::to_owned))
            .collect();
        names.sort();
        for id in names {
            let path = folder.join(&id);
            let (front, body): (PhaseFront, String) = read_front(&path.join(PHASE_FILE))?;
            let result = read_result(&path.join(RESULT_FILE))?;
            phases.push(Phase {
                number: number_of(&id),
                id,
                front,
                body,
                result,
            });
        }
    }
    Ok(Plan {
        dir: dir.to_path_buf(),
        front,
        body,
        phases,
        decisions: read_decisions(dir),
    })
}

pub fn plans_dir(folder: &Path, plans: &Path) -> PathBuf {
    folder.join(plans)
}

pub fn list(plans: &Path) -> PlanList {
    let Ok(entries) = fs::read_dir(plans) else {
        return PlanList::default();
    };
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.join(PLAN_FILE).is_file())
        .collect();
    dirs.sort();
    let mut list = PlanList::default();
    for dir in dirs {
        match read_plan(&dir) {
            Ok(plan) => list.plans.push(plan),
            Err(error) => list.errors.push(error),
        }
    }
    list
}
