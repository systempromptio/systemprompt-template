//! The skills a project offers a phase session (a port of `DynWork`'s
//! skills.ts, over this product's folders).
//!
//! They are `.claude/skills` and
//! `.agents/skills` of the home folder, then of every folder from the
//! filesystem root down to the project, each holding `<id>/SKILL.md`.
//!
//! One skill per id: the one nearest the project wins.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use systemprompt_device_members::routines::plans::split_front;

const ROOTS: &[&str] = &[".claude", ".agents"];
const SKILLS: &str = "skills";
const SKILL_FILE: &str = "SKILL.md";
const MAX_DEPTH: usize = 6;
const IGNORED: &[&str] = &["node_modules", ".git", ".venv", "venv", "__pycache__"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    pub id: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Roots {
    pub home: Option<PathBuf>,
    pub claude: bool,
    pub project: bool,
}

impl Default for Roots {
    fn default() -> Self {
        Self {
            home: dirs::home_dir(),
            claude: true,
            project: true,
        }
    }
}

#[derive(Deserialize)]
struct Front {
    name: Option<String>,
}

fn skill_of(file: &Path) -> Option<Skill> {
    let text = fs::read_to_string(file).ok()?;
    let (front, _body) = split_front(&text)?;
    let front: Front = serde_yaml::from_str(front).ok()?;
    let folder = file.parent()?.file_name()?.to_str()?.to_owned();
    let id = front
        .name
        .filter(|name| !name.trim().is_empty())
        .unwrap_or(folder);
    Some(Skill {
        id,
        path: file.to_path_buf(),
    })
}

fn scan(root: &Path, depth: usize, found: &mut Vec<Skill>) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default();
            if IGNORED.contains(&name) || depth >= MAX_DEPTH {
                continue;
            }
            let file = path.join(SKILL_FILE);
            if let Some(skill) = file.is_file().then(|| skill_of(&file)).flatten() {
                found.push(skill);
            } else {
                scan(&path, depth + 1, found);
            }
        }
    }
}

fn roots_of(folder: &Path, roots: &Roots) -> Vec<PathBuf> {
    ROOTS
        .iter()
        .filter(|root| roots.claude || **root != ".claude")
        .map(|root| folder.join(root).join(SKILLS))
        .collect()
}

pub fn list(directory: &Path, roots: &Roots) -> Vec<Skill> {
    let mut places: Vec<PathBuf> = Vec::new();
    if let Some(home) = &roots.home {
        places.extend(roots_of(home, roots));
    }
    if roots.project {
        let real = fs::canonicalize(directory).unwrap_or_else(|_missing| directory.to_path_buf());
        let mut chain: Vec<&Path> = real.ancestors().collect();
        chain.reverse();
        for folder in chain {
            if roots.home.as_deref().is_some_and(|home| home == folder) {
                continue;
            }
            places.extend(roots_of(folder, roots));
        }
    }
    let mut found = Vec::new();
    for place in places {
        scan(&place, 0, &mut found);
    }
    let mut by_id: BTreeMap<String, PathBuf> = BTreeMap::new();
    for skill in found {
        by_id.insert(skill.id, skill.path);
    }
    by_id
        .into_iter()
        .map(|(id, path)| Skill { id, path })
        .collect()
}

// Why: the phase brief names the skills a session may load by path.
pub fn brief(skills: &[Skill]) -> String {
    skills
        .iter()
        .map(|skill| format!("- {}: {}", skill.id, skill.path.display()))
        .collect::<Vec<_>>()
        .join("\n")
}
