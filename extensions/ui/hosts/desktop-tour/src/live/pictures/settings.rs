//! Settings at each of its sections, with the catalogue, the servers and
//! the permission rules held as their reads would leave them, and the new
//! rule's form part filled and tried.

use std::path::Path;

use systemprompt_harness::client::screen::settings::{FileRules, parse_file};
use systemprompt_ui_desktop::live::LiveApp;
use systemprompt_ui_desktop::live::rules::{HeldRules, ListedRule};
use systemprompt_ui_desktop::live::settings_agents::HeldCatalog;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::governance::PolicySource;
use systemprompt_ui_views::settings::{
    AgentRow, CatalogSource, RuleRow, ServerRow, ServerState, SettingsSection, SkillRow,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Observed, SceneError, settled, signed_in};

const RULES: &str =
    r#"{ "permission": { "bash": { "git push": "ask", "rm -rf *": "deny" }, "read": "allow" } }"#;

fn open(o: &Observed, section: SettingsSection) -> Result<LiveApp, SceneError> {
    let mut app = signed_in(o)?;
    app.open_settings(Some(section));
    if !app.settings_open() {
        return Err(SceneError::Unmet("Settings did not open"));
    }
    Ok(app)
}

fn at(o: &Observed, section: SettingsSection) -> Result<LiveApp, SceneError> {
    open(o, section).map(settled)
}

pub(super) fn account(o: &Observed) -> Result<LiveApp, SceneError> {
    at(o, SettingsSection::Account)
}

// Why: a signed-in person has a default model, the one new sessions start
// with; the picture shows it chosen as the live window does once one is set.
pub(super) fn models(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = open(o, SettingsSection::Models)?;
    if app.model.is_none() {
        app.model = app.models.first().map(|m| m.id.clone());
    }
    Ok(settled(app))
}

fn agent(id: &str, name: &str, description: Option<&str>, primary: bool) -> AgentRow {
    AgentRow {
        id: RowRef(id.to_owned()),
        name: name.to_owned(),
        source: if primary {
            CatalogSource::Instance
        } else {
            CatalogSource::Project
        },
        description: description.map(str::to_owned),
        primary,
    }
}

fn skill(id: &str, description: &str) -> SkillRow {
    SkillRow {
        id: RowRef(id.to_owned()),
        name: id.to_owned(),
        source: CatalogSource::BuiltIn,
        description: description.to_owned(),
    }
}

pub(super) fn agents(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = open(o, SettingsSection::Agents)?;
    app.settings.catalog.held = Some(HeldCatalog {
        agents: vec![
            agent(
                "build",
                "build",
                Some("Writes and runs code in the project"),
                true,
            ),
            agent(
                "plan",
                "plan",
                Some("Reads the project and plans a change without editing"),
                true,
            ),
            agent(
                "release-notes-writer-for-the-european-operations-team",
                "release-notes-writer-for-the-european-operations-team",
                None,
                false,
            ),
            agent(
                "review",
                "review",
                Some("Reviews a diff against the house rules"),
                false,
            ),
        ],
        skills: vec![
            skill("pdf", "Reads and fills PDF forms"),
            skill(
                "brand-voice",
                "Keeps copy to the house style guide and its vocabulary",
            ),
            skill("sql", "Writes read-only queries"),
        ],
        default: Some(RowRef("build".to_owned())),
    });
    Ok(settled(app))
}

fn server(id: &str, source: CatalogSource, state: ServerState) -> ServerRow {
    ServerRow {
        id: RowRef(id.to_owned()),
        name: id.to_owned(),
        source,
        state,
    }
}

pub(super) fn servers(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = open(o, SettingsSection::Servers)?;
    app.settings.servers.held = Some(vec![
        server(
            "systemprompt",
            CatalogSource::Instance,
            ServerState::Connected { tools: 24 },
        ),
        server("github", CatalogSource::Project, ServerState::NeedsSignIn),
        server(
            "filesystem",
            CatalogSource::BuiltIn,
            ServerState::Connected { tools: 7 },
        ),
        server(
            "warehouse-reporting-for-european-operations",
            CatalogSource::Project,
            ServerState::Failed {
                cause: "the server exited before it answered: missing WAREHOUSE_TOKEN".to_owned(),
            },
        ),
        server("linear", CatalogSource::Instance, ServerState::Connecting),
        server("slack", CatalogSource::Instance, ServerState::Disabled),
    ]);
    Ok(settled(app))
}

fn listed(layer: &str, source: PolicySource, rules: &FileRules) -> Vec<ListedRule> {
    rules
        .entries
        .iter()
        .enumerate()
        .map(|(index, entry)| ListedRule {
            row: RuleRow {
                id: RowRef(format!("{layer}.{index}")),
                rule: entry.rule.clone(),
                source,
                editable: rules.editable && entry.key.is_some(),
            },
            entry: entry.clone(),
        })
        .collect()
}

fn ruled(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = open(o, SettingsSection::Permissions)?;
    let user = parse_file(RULES, Path::new("/home/ada"))
        .map_err(|_bad| SceneError::Unmet("the fixture's rules did not parse"))?;
    let held = listed("user", PolicySource::User, &user);
    app.settings.rules.held = Some(HeldRules { user, listed: held });
    app.settings.rules.failed = None;
    Ok(app)
}

pub(super) fn permissions(o: &Observed) -> Result<LiveApp, SceneError> {
    ruled(o).map(settled)
}

// Why: the form with a permission typed and the pattern left empty after
// Add, so the field's invalid state shows beside a filled one.
pub(super) fn new_rule(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = ruled(o)?;
    app.settings.draft.permission = TextEdit::new("bash");
    app.settings.draft.pattern = TextEdit::default();
    app.settings.draft.tried = true;
    Ok(settled(app))
}

pub(super) fn appearance(o: &Observed) -> Result<LiveApp, SceneError> {
    at(o, SettingsSection::Appearance)
}

pub(super) fn notifications(o: &Observed) -> Result<LiveApp, SceneError> {
    at(o, SettingsSection::Notifications)
}

pub(super) fn shortcuts(o: &Observed) -> Result<LiveApp, SceneError> {
    at(o, SettingsSection::Shortcuts)
}

pub(super) fn updates(o: &Observed) -> Result<LiveApp, SceneError> {
    at(o, SettingsSection::Updates)
}

pub(super) fn about(o: &Observed) -> Result<LiveApp, SceneError> {
    at(o, SettingsSection::About)
}
