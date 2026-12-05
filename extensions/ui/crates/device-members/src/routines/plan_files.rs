//! A plan's files read and written in place with their bodies kept as they
//! are: `plan.md`'s front, the decisions under `decisions/` and a phase's
//! status in its `phase.md`.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::fs;
use std::path::Path;

use serde::Serialize;
use systemprompt_routines::plans::{
    DecisionFront, DecisionHow, DecisionStatus, PhaseFront, PhaseStatus, PlanFront, split_front,
};

const PLAN_FILE: &str = "plan.md";
const PHASE_FILE: &str = "phase.md";
const DECISIONS: &str = "decisions";
const PHASES: &str = "phases";
const MARKDOWN: &str = "md";

/// Why a plan's files could not be read or written.
#[derive(Debug, thiserror::Error)]
pub enum PlanFileError {
    #[error("the plan file could not be read or written")]
    Io(#[from] std::io::Error),
    #[error("the plan file has no frontmatter")]
    NoFront,
    #[error("the plan's frontmatter is not a plan")]
    Yaml(#[from] serde_yaml::Error),
    #[error("the plan has no file of that name")]
    Unknown,
}

/// One decision file: its name under `decisions/`, its front and its body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionFile {
    pub file: String,
    pub front: DecisionFront,
    pub body: String,
}

/// An answer a person gives a decision.
#[derive(Debug, Clone, Copy)]
pub struct DecisionAnswer<'a> {
    pub answer: &'a str,
    pub by: &'a str,
    pub at: &'a str,
    pub how: DecisionHow,
}

fn read_front<T: serde::de::DeserializeOwned>(file: &Path) -> Result<(T, String), PlanFileError> {
    let text = fs::read_to_string(file)?;
    let (front, body) = split_front(&text).ok_or(PlanFileError::NoFront)?;
    Ok((serde_yaml::from_str(front)?, body.to_owned()))
}

fn write_front<T: Serialize>(file: &Path, front: &T, body: &str) -> Result<(), PlanFileError> {
    let yaml = serde_yaml::to_string(front)?;
    let staged = file.with_extension("next");
    fs::write(&staged, format!("---\n{yaml}---\n\n{body}"))?;
    fs::rename(&staged, file)?;
    Ok(())
}

pub fn read_plan_front(dir: &Path) -> Result<(PlanFront, String), PlanFileError> {
    read_front(&dir.join(PLAN_FILE))
}

pub fn write_plan_front(dir: &Path, front: &PlanFront, body: &str) -> Result<(), PlanFileError> {
    write_front(&dir.join(PLAN_FILE), front, body)
}

// Why: a decision file the plan cannot read is left out, as the panel
// leaves out a plan it cannot read; an absent folder holds none.
pub fn read_decisions(dir: &Path) -> Vec<DecisionFile> {
    let Ok(entries) = fs::read_dir(dir.join(DECISIONS)) else {
        return Vec::new();
    };
    let mut found: Vec<DecisionFile> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == MARKDOWN))
        .filter_map(|path| {
            let file = path.file_name()?.to_str()?.to_owned();
            let (front, body) = read_front(&path).ok()?;
            Some(DecisionFile { file, front, body })
        })
        .collect();
    found.sort_by(|a, b| a.file.cmp(&b.file));
    found
}

fn named(dir: &Path, folder: &str, name: &str) -> Result<std::path::PathBuf, PlanFileError> {
    let plain = Path::new(name).file_name().is_some_and(|own| own == name);
    if !plain {
        return Err(PlanFileError::Unknown);
    }
    Ok(dir.join(folder).join(name))
}

pub fn answer_decision(
    dir: &Path,
    file: &str,
    answer: DecisionAnswer<'_>,
) -> Result<DecisionFile, PlanFileError> {
    let path = named(dir, DECISIONS, file)?;
    let (mut front, body): (DecisionFront, String) = read_front(&path)?;
    front.status = DecisionStatus::Answered;
    front.answer = Some(answer.answer.to_owned());
    front.answered_by = Some(answer.by.to_owned());
    front.answered = Some(answer.at.to_owned());
    front.how = Some(answer.how);
    write_front(&path, &front, &body)?;
    Ok(DecisionFile {
        file: file.to_owned(),
        front,
        body,
    })
}

pub fn set_phase_status(dir: &Path, phase: &str, status: PhaseStatus) -> Result<(), PlanFileError> {
    let path = named(dir, PHASES, phase)?.join(PHASE_FILE);
    let (mut front, body): (PhaseFront, String) = read_front(&path)?;
    front.status = Some(status);
    write_front(&path, &front, &body)
}
