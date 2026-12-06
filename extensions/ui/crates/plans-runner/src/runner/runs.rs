//! `runs.json` in the extension's state: the plans with a run in progress
//! and the process group of every check that is running, so a restart
//! resumes the runs and kills a check the last run left behind.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use crate::handle::{PlanRunMode, PlanRunScope};
use crate::store::write_atomic;
use crate::verify::CheckWatch;

pub const RUNS_FILE: &str = "runs.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunEntry {
    pub dir: PathBuf,
    pub mode: PlanRunMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default)]
    pub scope: PlanRunScope,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunsFile {
    #[serde(default)]
    pub plans: Vec<RunEntry>,
    #[serde(default)]
    pub checks: BTreeSet<u32>,
}

pub fn load(state: &Path) -> RunsFile {
    fs::read_to_string(state.join(RUNS_FILE))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save(state: &Path, runs: &RunsFile) {
    let written = serde_json::to_string_pretty(runs)
        .map_err(|error| error.to_string())
        .and_then(|text| {
            write_atomic(&state.join(RUNS_FILE), &text).map_err(|error| error.to_string())
        });
    if let Err(error) = written {
        tracing::warn!(%error, "the plans runs file could not be written");
    }
}

#[derive(Debug)]
pub struct RunsStore {
    state: PathBuf,
    file: Mutex<RunsFile>,
}

impl RunsStore {
    pub fn open(state: &Path) -> Self {
        Self {
            state: state.to_path_buf(),
            file: Mutex::new(load(state)),
        }
    }

    fn change(&self, work: impl FnOnce(&mut RunsFile)) {
        let mut file = self.file.lock().unwrap_or_else(PoisonError::into_inner);
        work(&mut file);
        save(&self.state, &file);
    }

    pub fn snapshot(&self) -> RunsFile {
        self.file
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn add_plan(&self, entry: RunEntry) {
        self.change(|file| {
            file.plans.retain(|own| own.dir != entry.dir);
            file.plans.push(entry);
        });
    }

    pub fn remove_plan(&self, dir: &Path) {
        self.change(|file| file.plans.retain(|own| own.dir != dir));
    }

    pub fn entry(&self, dir: &Path) -> Option<RunEntry> {
        self.snapshot().plans.into_iter().find(|own| own.dir == dir)
    }

    pub fn clear_checks(&self) -> BTreeSet<u32> {
        let mut left = BTreeSet::new();
        self.change(|file| left = std::mem::take(&mut file.checks));
        left
    }
}

impl CheckWatch for RunsStore {
    fn started(&self, group: u32) {
        self.change(|file| {
            file.checks.insert(group);
        });
    }

    fn ended(&self, group: u32) {
        self.change(|file| {
            file.checks.remove(&group);
        });
    }
}
