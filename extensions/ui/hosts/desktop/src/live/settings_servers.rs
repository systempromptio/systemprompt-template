//! Settings' MCP servers: the servers the engine runs for the open project,
//! read from the engine (`Engine::mcp_status`) and named as the instance's
//! when its governor offers them, else the project's. The engine says when
//! a server's state changes (`EngineEvent::McpChanged`), and the list is
//! read again then while the section is open. The engine has no reconnect
//! or sign-in of its own, so the rows are read only.

use std::path::{Path, PathBuf};

use systemprompt_engine::mcp::{ServerStatus, StatusMap};
use systemprompt_engine::run::{Engine, EngineEvent, Governor};
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::settings::{
    CatalogSource, ServerRow, ServerState, SettingsCatalog, SettingsSection,
};
use systemprompt_ui_views::transcript::RowRef;

use super::{Effect, Event, LiveApp};

#[derive(Debug, Clone)]
pub enum ServersEffect {
    Read { project: PathBuf },
}

/// Why the servers could not be listed, naming the project.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ServersFailure {
    #[error("the engine could not list the MCP servers for {0}")]
    Unread(String),
}

#[derive(Debug, Clone)]
pub enum ServersEvent {
    Read {
        project: PathBuf,
        result: Result<Vec<ServerRow>, ServersFailure>,
    },
}

/// The servers as Settings holds them: the last read and why the latest
/// failed.
#[derive(Debug, Clone, Default)]
pub struct ServersState {
    pub held: Option<Vec<ServerRow>>,
    pub failed: Option<ServersFailure>,
}

fn cause_line(text: &str) -> String {
    text.lines().next().unwrap_or_default().trim().to_owned()
}

fn state_of(status: &ServerStatus) -> ServerState {
    match status {
        ServerStatus::Connecting => ServerState::Connecting,
        ServerStatus::Connected { tools } => ServerState::Connected { tools: *tools },
        ServerStatus::Failed { error } => ServerState::Failed {
            cause: cause_line(error),
        },
        ServerStatus::NeedsAuth => ServerState::NeedsSignIn,
        ServerStatus::Disabled => ServerState::Disabled,
    }
}

#[must_use]
pub fn server_rows(statuses: &StatusMap, offered: &[String]) -> Vec<ServerRow> {
    statuses
        .iter()
        .map(|(name, status)| ServerRow {
            id: RowRef(name.clone()),
            name: name.clone(),
            source: if offered.contains(name) {
                CatalogSource::Instance
            } else {
                CatalogSource::Project
            },
            state: state_of(status),
        })
        .collect()
}

// Why: the names of the servers the instance manages, which the engine
// runs beside the project's own under the same map.
#[must_use]
pub fn offered_names(governor: &dyn Governor) -> Vec<String> {
    governor
        .mcp_servers()
        .into_iter()
        .map(|spec| spec.name)
        .collect()
}

impl LiveApp {
    // Why: with no project chosen the engine runs no servers, so the list
    // is empty rather than read.
    pub(super) fn read_servers(&mut self) {
        self.settings.servers.failed = None;
        match self.project.clone() {
            Some(project) => self.push(Effect::Servers(ServersEffect::Read { project })),
            None => self.settings.servers.held = Some(Vec::new()),
        }
    }

    pub(super) fn on_servers(&mut self, event: ServersEvent) {
        let ServersEvent::Read { project, result } = event;
        if self.project.as_deref() != Some(project.as_path()) {
            return;
        }
        match result {
            Ok(rows) => {
                self.settings.servers.held = Some(rows);
                self.settings.servers.failed = None;
            },
            Err(failure) => self.settings.servers.failed = Some(failure),
        }
    }

    fn servers_shown(&self, directory: &Path) -> bool {
        self.settings_open()
            && self.settings.section == Some(SettingsSection::Servers)
            && self.project.as_deref() == Some(directory)
    }

    // Why: a server that connects, fails or asks for a sign-in while the
    // section is open is drawn in its new state.
    pub(super) fn follow_servers(&mut self, events: &[EngineEvent]) {
        let changed = events.iter().any(|event| {
            matches!(event, EngineEvent::McpChanged { directory } if self.servers_shown(directory))
        });
        if changed {
            self.read_servers();
        }
    }
}

// Why: the two engine sections together: each read as it opens, its load
// while the first read is out, and the rows the page draws.
impl LiveApp {
    // Why: the servers and the agents are the engine's and read as their
    // section opens, so a list is never older than the visit.
    pub(super) fn read_section(&mut self) {
        match self.settings.section {
            Some(SettingsSection::Servers) => self.read_servers(),
            Some(SettingsSection::Agents) => self.read_catalog(),
            _ => {},
        }
    }

    // Why: the open section's own read, when it has one: in flight until
    // its first answer, failed with the cause the read gave.
    #[must_use]
    pub fn section_load(&self) -> Option<PageLoad> {
        let (held, failed) = match self.settings.section {
            Some(SettingsSection::Servers) => (
                self.settings.servers.held.is_some(),
                self.settings
                    .servers
                    .failed
                    .as_ref()
                    .map(ToString::to_string),
            ),
            Some(SettingsSection::Agents) => (
                self.settings.catalog.held.is_some(),
                self.settings
                    .catalog
                    .failed
                    .as_ref()
                    .map(ToString::to_string),
            ),
            _ => return None,
        };
        match failed {
            Some(cause) => Some(PageLoad::Failed { cause }),
            None => (!held).then_some(PageLoad::Loading),
        }
    }

    #[must_use]
    pub fn settings_catalog(&self) -> SettingsCatalog {
        let held = self.settings.catalog.held.clone().unwrap_or_default();
        SettingsCatalog {
            servers: self.settings.servers.held.clone().unwrap_or_default(),
            agents: held.agents,
            skills: held.skills,
            default_agent: held.default,
        }
    }
}

// Why: `offered` is read from the governor as the read leaves the window,
// so the sources follow the instance the engine runs under.
pub async fn run(engine: Engine, offered: Vec<String>, effect: ServersEffect) -> Event {
    let ServersEffect::Read { project } = effect;
    let result = engine
        .mcp_status(&project)
        .await
        .map(|statuses| server_rows(&statuses, &offered))
        .map_err(|error| {
            tracing::warn!(%error, project = %project.display(), "the MCP servers could not be listed");
            ServersFailure::Unread(project.display().to_string())
        });
    Event::Servers(ServersEvent::Read { project, result })
}
