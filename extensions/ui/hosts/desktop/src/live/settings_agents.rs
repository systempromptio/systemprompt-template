//! Settings' agents and skills: the agents and skills the engine finds for the
//! open project (`Engine::agents`,
//!
//! `Engine::skills`), each named as the project's when its file sits in the
//! project, built in when the engine ships it, else the instance's (the
//! manifest is applied to the user's configuration).
//!
//! The default agent is the settings' `default_agent`, or the engine's first
//! leading agent while none is set; choosing another writes it to the user's
//! settings file, a save with its in-flight and refused states, and reads the
//! list again once it lands.

use std::path::{Path, PathBuf};

// JSON: the engine's settings writer takes the file's own JSON value, so
// the default agent's name crosses that boundary as one.
use serde_json::Value;
use systemprompt_engine::config::{
    AgentDef, Layout, Loaded, Origin, Paths, Skill, update_global_setting,
};
use systemprompt_engine::run::Engine;
use systemprompt_ui_views::settings::{AgentRow, CatalogSource, SaveState, SkillRow};
use systemprompt_ui_views::transcript::RowRef;

use super::{Effect, Event, LiveApp};

pub const AGENT_KEY: &str = "default-agent";
const DEFAULT_AGENT: &str = "default_agent";

#[derive(Debug, Clone)]
pub enum CatalogEffect {
    Read { project: PathBuf },
    SetDefault { name: String },
}

/// Why the agents and skills could not be read, or the default not saved.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CatalogFailure {
    #[error("the engine could not list the agents and skills for {0}")]
    Unread(String),
    #[error("the settings file {0} could not be written")]
    Unwritten(String),
    #[error("the agents have not been read yet; open the section again")]
    NotRead,
    #[error("{0} runs only under another agent, so it cannot be the default")]
    NotLeading(String),
}

/// One read: the agents, the skills and the agent a new session starts with.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HeldCatalog {
    pub agents: Vec<AgentRow>,
    pub skills: Vec<SkillRow>,
    pub default: Option<RowRef>,
}

#[derive(Debug, Clone)]
pub enum CatalogEvent {
    Read {
        project: PathBuf,
        result: Result<HeldCatalog, CatalogFailure>,
    },
    Written(Result<(), CatalogFailure>),
}

/// The catalogue as Settings holds it: the last read, why the latest
/// failed, and the default as last saved, which a refused save puts back.
#[derive(Debug, Clone, Default)]
pub struct CatalogState {
    pub held: Option<HeldCatalog>,
    pub failed: Option<CatalogFailure>,
    pub written: Option<RowRef>,
}

fn source_of(path: &Path, project: &Path) -> CatalogSource {
    if path.starts_with(project) {
        CatalogSource::Project
    } else {
        CatalogSource::Instance
    }
}

fn agent_source(origin: &Origin, project: &Path) -> CatalogSource {
    match origin {
        // Why: an agent a compiled-in extension contributes ships with the app.
        Origin::Builtin | Origin::Extension(_) => CatalogSource::BuiltIn,
        Origin::File(path) => source_of(path, project),
        Origin::Settings => CatalogSource::Instance,
    }
}

fn one_line(text: &str) -> String {
    text.lines().next().unwrap_or_default().trim().to_owned()
}

#[must_use]
pub fn held_catalog(
    project: &Path,
    agents: &[AgentDef],
    skills: &[Skill],
    chosen: Option<&str>,
) -> HeldCatalog {
    let agents: Vec<AgentRow> = agents
        .iter()
        .map(|a| AgentRow {
            id: RowRef(a.name.clone()),
            name: a.name.clone(),
            source: agent_source(&a.origin, project),
            description: a.description.as_deref().map(one_line),
            primary: a.mode.is_primary(),
        })
        .collect();
    let default = chosen
        .and_then(|name| agents.iter().find(|a| a.primary && a.name == name))
        .or_else(|| agents.iter().find(|a| a.primary))
        .map(|a| a.id.clone());
    let skills = skills
        .iter()
        .map(|k| SkillRow {
            id: RowRef(k.name.clone()),
            name: k.name.clone(),
            source: source_of(&k.location, project),
            description: one_line(&k.description),
        })
        .collect();
    HeldCatalog {
        agents,
        skills,
        default,
    }
}

impl LiveApp {
    pub(super) fn read_catalog(&mut self) {
        self.settings.catalog.failed = None;
        match self.project.clone() {
            Some(project) => self.push(Effect::Catalog(CatalogEffect::Read { project })),
            None => self.settings.catalog.held = Some(HeldCatalog::default()),
        }
    }

    fn refuse_agent(&mut self, failure: &CatalogFailure) {
        let cause = failure.to_string();
        self.settings
            .saves
            .set(AGENT_KEY, SaveState::Refused { cause });
    }

    pub(super) fn choose_agent(&mut self, id: &RowRef) {
        let saving = self.settings.saves.get(AGENT_KEY) == SaveState::Saving;
        let Some(held) = self.settings.catalog.held.as_mut() else {
            self.refuse_agent(&CatalogFailure::NotRead);
            return;
        };
        if held.default.as_ref() == Some(id) {
            return;
        }
        let Some(agent) = held.agents.iter().find(|a| &a.id == id).cloned() else {
            self.refuse_agent(&CatalogFailure::NotRead);
            return;
        };
        if !agent.primary {
            self.refuse_agent(&CatalogFailure::NotLeading(agent.name));
            return;
        }
        if !saving {
            self.settings.catalog.written = held.default.clone();
        }
        held.default = Some(id.clone());
        self.settings.saves.set(AGENT_KEY, SaveState::Saving);
        self.push(Effect::Catalog(CatalogEffect::SetDefault {
            name: agent.name,
        }));
    }

    pub(super) fn on_catalog(&mut self, event: CatalogEvent) {
        match event {
            CatalogEvent::Read { project, result } => {
                if self.project.as_deref() != Some(project.as_path()) {
                    return;
                }
                match result {
                    Ok(mut held) => {
                        let saving = self.settings.saves.get(AGENT_KEY) == SaveState::Saving;
                        if let (true, Some(shown)) = (saving, &self.settings.catalog.held) {
                            held.default.clone_from(&shown.default);
                        }
                        self.settings.catalog.held = Some(held);
                        self.settings.catalog.failed = None;
                    },
                    Err(failure) => self.settings.catalog.failed = Some(failure),
                }
            },
            CatalogEvent::Written(Ok(())) => {
                self.settings.saves.set(AGENT_KEY, SaveState::Saved);
                self.read_catalog();
            },
            CatalogEvent::Written(Err(failure)) => {
                let written = self.settings.catalog.written.clone();
                if let Some(held) = self.settings.catalog.held.as_mut() {
                    held.default = written;
                }
                self.refuse_agent(&failure);
            },
        }
    }
}

async fn read_catalog_of(
    engine: &Engine,
    layout: &Layout,
    paths: &Paths,
    project: &Path,
) -> Result<HeldCatalog, CatalogFailure> {
    let unread = |error: &dyn std::fmt::Display| {
        tracing::warn!(%error, project = %project.display(), "the agents and skills could not be read");
        CatalogFailure::Unread(project.display().to_string())
    };
    let agents = engine.agents(project).await.map_err(|e| unread(&e))?;
    let skills = engine.skills(project).await.map_err(|e| unread(&e))?;
    let loaded = Loaded::load(paths, layout, project, Vec::new()).map_err(|e| unread(&e))?;
    let chosen = loaded.settings.default_agent.as_deref();
    Ok(held_catalog(project, &agents, &skills, chosen))
}

fn write_default_agent(layout: &Layout, paths: &Paths, name: &str) -> Result<(), CatalogFailure> {
    let value = Value::String(name.to_owned());
    update_global_setting(paths, layout, &[DEFAULT_AGENT], Some(&value))
        .map(drop)
        .map_err(|error| {
            let path = layout.global_settings(paths);
            tracing::warn!(%error, path = %path.display(), "the default agent was not written");
            CatalogFailure::Unwritten(path.display().to_string())
        })
}

pub async fn run(engine: Engine, layout: &Layout, paths: &Paths, effect: CatalogEffect) -> Event {
    match effect {
        CatalogEffect::Read { project } => {
            let result = read_catalog_of(&engine, layout, paths, &project).await;
            Event::Catalog(CatalogEvent::Read { project, result })
        },
        CatalogEffect::SetDefault { name } => Event::Catalog(CatalogEvent::Written(
            write_default_agent(layout, paths, &name),
        )),
    }
}
