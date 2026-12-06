//! `runs.json` in the extension's state: the plans with a run in progress
//! and the process group of every check that is running with its spawn
//! marker, so a restart resumes the runs and stops a check the last run left
//! behind only while the marker shows it is still that check.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use crate::handle::{PlanRunMode, PlanRunScope};
use crate::store::{PlanError, write_atomic};
use crate::verify::{CheckWatch, GroupMark};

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
    pub groups: Vec<GroupMark>,
}

pub const SET_ASIDE: &str = "runs.json.unreadable";

pub fn load(state: &Path) -> Result<RunsFile, RunsError> {
    let text = match fs::read_to_string(state.join(RUNS_FILE)) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(RunsFile::default());
        },
        Err(error) => return Err(RunsError::Read(error)),
    };
    serde_json::from_str(&text).map_err(RunsError::Decode)
}

#[derive(Debug, thiserror::Error)]
pub enum RunsError {
    #[error("the plans runs file could not be encoded")]
    Encode(#[from] serde_json::Error),
    #[error(transparent)]
    Write(#[from] PlanError),
    #[error("the plans runs file could not be read")]
    Read(#[source] std::io::Error),
    #[error("the plans runs file does not parse")]
    Decode(#[source] serde_json::Error),
}

impl RunsError {
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Encode(_) => "encode",
            Self::Write(error) => error.kind.code(),
            Self::Read(_) => "read",
            Self::Decode(_) => "decode",
        }
    }
}

fn save(state: &Path, runs: &RunsFile) -> Result<(), RunsError> {
    let text = serde_json::to_string_pretty(runs)?;
    write_atomic(&state.join(RUNS_FILE), &text)?;
    Ok(())
}

#[derive(Debug)]
pub struct RunsStore {
    state: PathBuf,
    file: Mutex<RunsFile>,
}

impl RunsStore {
    pub fn open(state: &Path) -> Result<Self, RunsError> {
        Ok(Self {
            state: state.to_path_buf(),
            file: Mutex::new(load(state)?),
        })
    }

    pub fn set_aside(state: &Path) -> Result<Self, RunsError> {
        fs::rename(state.join(RUNS_FILE), state.join(SET_ASIDE)).map_err(RunsError::Read)?;
        Ok(Self {
            state: state.to_path_buf(),
            file: Mutex::new(RunsFile::default()),
        })
    }

    fn change(&self, work: impl FnOnce(&mut RunsFile)) -> Result<(), RunsError> {
        let mut file = self.file.lock().unwrap_or_else(PoisonError::into_inner);
        let mut next = file.clone();
        work(&mut next);
        save(&self.state, &next)?;
        *file = next;
        drop(file);
        Ok(())
    }

    pub fn snapshot(&self) -> RunsFile {
        self.file
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn add_plan(&self, entry: RunEntry) -> Result<(), RunsError> {
        self.change(|file| {
            file.plans.retain(|own| own.dir != entry.dir);
            file.plans.push(entry);
        })
    }

    pub fn remove_plan(&self, dir: &Path) -> Result<(), RunsError> {
        self.change(|file| file.plans.retain(|own| own.dir != dir))
    }

    pub fn entry(&self, dir: &Path) -> Option<RunEntry> {
        self.snapshot().plans.into_iter().find(|own| own.dir == dir)
    }

    pub fn state(&self) -> &Path {
        &self.state
    }

    pub fn clear_checks(&self) -> Result<(), RunsError> {
        self.change(|file| file.groups.clear())
    }
}

impl CheckWatch for RunsStore {
    fn started(&self, recorded: GroupMark) -> Result<(), RunsError> {
        self.change(|file| {
            file.groups.retain(|own| own.group != recorded.group);
            file.groups.push(recorded);
        })
    }

    fn ended(&self, group: u32) -> Result<(), RunsError> {
        self.change(|file| file.groups.retain(|own| own.group != group))
    }
}
