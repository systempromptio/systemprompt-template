//! What the MCP servers and the agents and skills sections read: each
//! server the engine runs for the project with where it is configured and
//! how it stands, and each agent and skill the engine finds, with the
//! default agent among them. Core's engine reports these as its own types
//! (`ServerStatus`, `AgentDef`, `Skill`), which this crate does not link,
//! so the host reduces them to the rows below.

use crate::transcript::RowRef;

/// Where a server, an agent or a skill comes from: the instance's manifest,
/// the project's own files, or the engine itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CatalogSource {
    Instance,
    Project,
    BuiltIn,
}

/// How one MCP server stands. A failure keeps its cause; a server that
/// answered that it needs credentials is waiting for a sign-in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerState {
    Connecting,
    Connected { tools: usize },
    Failed { cause: String },
    NeedsSignIn,
    Disabled,
}

/// One MCP server as the list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerRow {
    pub id: RowRef,
    pub name: String,
    pub source: CatalogSource,
    pub state: ServerState,
}

/// One agent; `primary` when it can lead a session and so be the default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentRow {
    pub id: RowRef,
    pub name: String,
    pub source: CatalogSource,
    pub description: Option<String>,
    pub primary: bool,
}

/// One skill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillRow {
    pub id: RowRef,
    pub name: String,
    pub source: CatalogSource,
    pub description: String,
}

/// The servers, agents and skills the two sections list, and the agent a
/// new session starts with. The default lists nothing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SettingsCatalog {
    pub servers: Vec<ServerRow>,
    pub agents: Vec<AgentRow>,
    pub skills: Vec<SkillRow>,
    pub default_agent: Option<RowRef>,
}
