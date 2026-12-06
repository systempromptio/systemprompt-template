//! A plan's decisions (a port of `DynWork`'s decisions.ts).
//!
//! What the agent asks a person (`pending`, holding the phase it blocks),
//! what the AI decides (`decided`) and what a person answers (`answered`).
//!
//! A decision is one file, `decisions/NNN-name.md`, numbered from the highest
//! number taken, a broken file still holding its number.

use std::fs;
use std::path::Path;

use systemprompt_device_members::routines::plans::{
    DecisionFront, DecisionHow, DecisionOption, DecisionOrigin, DecisionStatus,
};
use systemprompt_device_members::routines::{
    DecisionAnswer, DecisionFile, answer_decision, read_decisions,
};

use crate::store::{Plan, PlanError, PlanErrorKind, PlanLocks, write_atomic};

pub const DECISIONS: &str = "decisions";
pub const PERSON: &str = "user";
const SLUG_MAX: usize = 48;

pub fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.trim().chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
        if out.len() >= SLUG_MAX {
            break;
        }
    }
    let out = out.trim_end_matches('-').to_owned();
    if out.is_empty() {
        "plan".to_owned()
    } else {
        out
    }
}

pub fn next_number(dir: &Path) -> u32 {
    let Ok(entries) = fs::read_dir(dir.join(DECISIONS)) else {
        return 1;
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name();
            let name = name.to_str()?;
            name.split('-').next()?.parse::<u32>().ok()
        })
        .max()
        .map_or(1, |high| high + 1)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    pub question: String,
    pub options: Vec<DecisionOption>,
    pub phase: Option<String>,
    pub blocks: Option<String>,
    pub to: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decide {
    pub question: String,
    pub answer: String,
    pub phase: Option<String>,
    pub review: bool,
}

fn base(id: u32, status: DecisionStatus, question: &str, now: &str) -> DecisionFront {
    DecisionFront {
        id,
        status,
        origin: Some(DecisionOrigin::Ai),
        question: question.to_owned(),
        options: Vec::new(),
        to: None,
        phase: None,
        blocks: None,
        asked: Some(now.to_owned()),
        answer: None,
        answered_by: None,
        answered: None,
        how: None,
        rejected: Vec::new(),
        review: None,
        supersedes: None,
    }
}

fn written(dir: &Path, front: DecisionFront, body: &str) -> Result<DecisionFile, PlanError> {
    let file = format!("{:03}-{}.md", front.id, slug(&front.question));
    let path = dir.join(DECISIONS).join(&file);
    let yaml = serde_yaml::to_string(&front)
        .map_err(|error| PlanError::new(&path, PlanErrorKind::Yaml, &error))?;
    write_atomic(&path, &format!("---\n{yaml}---\n\n{body}"))?;
    Ok(DecisionFile {
        file,
        front,
        body: body.to_owned(),
    })
}

pub fn ask(
    locks: &PlanLocks,
    dir: &Path,
    input: &Ask,
    now: &str,
) -> Result<DecisionFile, PlanError> {
    locks.locked(&dir.join(DECISIONS), || {
        let mut front = base(
            next_number(dir),
            DecisionStatus::Pending,
            &input.question,
            now,
        );
        front.options.clone_from(&input.options);
        front.phase.clone_from(&input.phase);
        front.blocks.clone_from(&input.blocks);
        front.to.clone_from(&input.to);
        written(dir, front, "")
    })
}

pub fn decide(
    locks: &PlanLocks,
    dir: &Path,
    input: &Decide,
    now: &str,
) -> Result<DecisionFile, PlanError> {
    locks.locked(&dir.join(DECISIONS), || {
        let mut front = base(
            next_number(dir),
            DecisionStatus::Decided,
            &input.question,
            now,
        );
        front.answer = Some(input.answer.clone());
        front.answered = Some(now.to_owned());
        front.phase.clone_from(&input.phase);
        front.review = input.review.then_some(true);
        written(dir, front, "")
    })
}

// Why: core writes the answer; the options not chosen are then kept as
// rejected, as DynWork's answer did.
#[derive(Debug, Clone, Copy)]
pub struct Answer<'a> {
    pub file: &'a str,
    pub text: &'a str,
    pub how: DecisionHow,
}

pub fn answer(
    locks: &PlanLocks,
    dir: &Path,
    given: &Answer<'_>,
    now: &str,
) -> Result<DecisionFile, PlanError> {
    let Answer { file, text, how } = *given;
    let path = dir.join(DECISIONS).join(file);
    locks.locked(&dir.join(DECISIONS), || {
        let answered = answer_decision(
            dir,
            file,
            DecisionAnswer {
                answer: text,
                by: PERSON,
                at: now,
                how,
            },
        )
        .map_err(|error| PlanError::new(&path, PlanErrorKind::Io, &error))?;
        let rejected: Vec<String> = answered
            .front
            .options
            .iter()
            .filter(|option| option.label != text)
            .map(|option| option.label.clone())
            .collect();
        if rejected.is_empty() || answered.front.options.len() == rejected.len() {
            return Ok(answered);
        }
        let mut front = answered.front;
        front.rejected = rejected;
        let yaml = serde_yaml::to_string(&front)
            .map_err(|error| PlanError::new(&path, PlanErrorKind::Yaml, &error))?;
        write_atomic(&path, &format!("---\n{yaml}---\n\n{}", answered.body))?;
        Ok(DecisionFile {
            file: answered.file,
            front,
            body: answered.body,
        })
    })
}

pub fn held_question(plan: &Plan, phase: &str) -> Option<String> {
    let own = plan.phase(phase)?;
    plan.decisions
        .iter()
        .find(|file| {
            file.front.status == DecisionStatus::Pending
                && file
                    .front
                    .blocks
                    .as_deref()
                    .is_some_and(|blocks| own.named(blocks))
        })
        .map(|file| file.front.question.clone())
}

pub fn answers_for(plan: &Plan, phase: &str) -> String {
    let Some(own) = plan.phase(phase) else {
        return String::new();
    };
    plan.decisions
        .iter()
        .filter(|file| {
            matches!(
                file.front.status,
                DecisionStatus::Answered | DecisionStatus::Decided
            )
        })
        .filter(|file| {
            let of = file.front.phase.as_deref().or(file.front.blocks.as_deref());
            of.is_none_or(|key| own.named(key))
        })
        .filter_map(|file| {
            let answer = file.front.answer.as_deref()?;
            Some(format!("- {}: {answer}", file.front.question))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn pending(dir: &Path) -> Vec<DecisionFile> {
    read_decisions(dir)
        .into_iter()
        .filter(|file| file.front.status == DecisionStatus::Pending)
        .collect()
}
