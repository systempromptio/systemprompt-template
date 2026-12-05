//! Settings' agents and skills: opening the section reads them from the
//! engine, each named as built in, the instance's or the project's; the
//! default agent is chosen through a save that shows Saving and settles
//! Saved and read again, or refused with its cause and the agent it went
//! back to; a subagent cannot be the default.

use std::path::PathBuf;

use serde_json::Map;
use systemprompt_engine::config::{AgentDef, AgentMode, Origin, Skill};
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::settings::{CatalogSource, SaveState, SettingsIntent, SettingsSection};
use systemprompt_ui_views::transcript::RowRef;

use super::super::settings::apply;
use super::super::settings_agents::{
    AGENT_KEY, CatalogEffect, CatalogEvent, CatalogFailure, held_catalog,
};
use super::super::{Effect, Event, LiveApp};
use super::signed_in;

const PROJECT: &str = "/work/acme";

fn agent(name: &str, mode: AgentMode, origin: Origin) -> AgentDef {
    let mut def = AgentDef::new(name, mode);
    def.description = Some(format!("The {name} agent\nwith more"));
    def.origin = origin;
    def
}

fn skill(name: &str, location: &str) -> Skill {
    Skill {
        name: name.to_owned(),
        description: "Cut a release".to_owned(),
        location: PathBuf::from(location),
        dir: PathBuf::from(location),
        body: String::new(),
        extra: Map::new(),
    }
}

fn read(app: &mut LiveApp, chosen: Option<&str>) {
    let agents = [
        agent("build", AgentMode::Primary, Origin::Builtin),
        agent(
            "reviewer",
            AgentMode::Primary,
            Origin::File("/home/a/.config/agents/reviewer.md".into()),
        ),
        agent(
            "explore",
            AgentMode::Subagent,
            Origin::File("/work/acme/.agents/explore.md".into()),
        ),
    ];
    let skills = [skill("release", "/work/acme/.skills/release/SKILL.md")];
    let held = held_catalog(PROJECT.as_ref(), &agents, &skills, chosen);
    app.on(Event::Catalog(CatalogEvent::Read {
        project: PROJECT.into(),
        result: Ok(held),
    }));
}

fn opened() -> LiveApp {
    let mut app = signed_in();
    apply(
        &mut app,
        SettingsIntent::OpenSection(SettingsSection::Agents),
    );
    assert_eq!(app.section_load(), Some(PageLoad::Loading));
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Catalog(CatalogEffect::Read { .. })))
    );
    read(&mut app, None);
    app
}

fn id(name: &str) -> RowRef {
    RowRef(name.to_owned())
}

#[test]
fn opening_the_section_lists_the_agents_and_skills_with_their_sources() {
    let app = opened();
    let catalog = app.settings_catalog();
    let sources: Vec<CatalogSource> = catalog.agents.iter().map(|a| a.source).collect();
    assert_eq!(
        sources,
        [
            CatalogSource::BuiltIn,
            CatalogSource::Instance,
            CatalogSource::Project
        ]
    );
    assert_eq!(
        catalog.agents[0].description.as_deref(),
        Some("The build agent")
    );
    assert!(!catalog.agents[2].primary);
    assert_eq!(catalog.skills[0].source, CatalogSource::Project);
    assert_eq!(
        catalog.default_agent,
        Some(id("build")),
        "the first leading agent while none is set"
    );
}

#[test]
fn the_setting_names_the_default_and_a_subagent_never_is() {
    let mut app = opened();
    read(&mut app, Some("reviewer"));
    assert_eq!(app.settings_catalog().default_agent, Some(id("reviewer")));
    read(&mut app, Some("explore"));
    assert_eq!(app.settings_catalog().default_agent, Some(id("build")));
}

#[test]
fn a_chosen_default_is_saved_and_read_again_once_it_lands() {
    let mut app = opened();
    apply(&mut app, SettingsIntent::SetDefaultAgent(id("reviewer")));
    assert_eq!(app.settings.saves.get(AGENT_KEY), SaveState::Saving);
    assert_eq!(app.settings_catalog().default_agent, Some(id("reviewer")));
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Catalog(CatalogEffect::SetDefault { name })] if name == "reviewer"
    ));
    read(&mut app, None);
    assert_eq!(
        app.settings_catalog().default_agent,
        Some(id("reviewer")),
        "a read in flight keeps the choice"
    );
    app.on(Event::Catalog(CatalogEvent::Written(Ok(()))));
    assert_eq!(app.settings.saves.get(AGENT_KEY), SaveState::Saved);
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Catalog(CatalogEffect::Read { .. })))
    );
}

#[test]
fn a_refused_save_puts_the_default_back_and_says_why() {
    let mut app = opened();
    apply(&mut app, SettingsIntent::SetDefaultAgent(id("reviewer")));
    app.take_effects();
    let failure = CatalogFailure::Unwritten("/home/a/.config/settings.json".to_owned());
    app.on(Event::Catalog(CatalogEvent::Written(Err(failure.clone()))));
    assert_eq!(app.settings_catalog().default_agent, Some(id("build")));
    assert_eq!(
        app.settings.saves.get(AGENT_KEY),
        SaveState::Refused {
            cause: failure.to_string()
        }
    );
}

#[test]
fn a_subagent_is_refused_as_the_default_with_why() {
    let mut app = opened();
    apply(&mut app, SettingsIntent::SetDefaultAgent(id("explore")));
    assert_eq!(app.take_effects().len(), 0);
    assert_eq!(
        app.settings.saves.get(AGENT_KEY),
        SaveState::Refused {
            cause: CatalogFailure::NotLeading("explore".to_owned()).to_string()
        }
    );
    assert_eq!(app.settings_catalog().default_agent, Some(id("build")));
}
