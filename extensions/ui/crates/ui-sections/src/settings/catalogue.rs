//! What the instance holds for the account: who is signed in where, the
//! models, agents and MCP servers it offers, and the policy it sets.

use crate::row::RowRef;

/// How the instance's copy of this account stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SyncState {
    #[default]
    Synced,
    Syncing,
    Waiting,
    Offline,
    SignedOut,
}

/// Who is signed in, and to which instance.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AccountFacts {
    pub user: Option<String>,
    pub organisation: Option<String>,
    pub instance: String,
    pub address: String,
    pub sync: SyncState,
}

/// An instance the device knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstanceRow {
    pub id: RowRef,
    pub name: String,
    pub address: String,
    pub active: bool,
}

/// A model the instance offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelChoice {
    pub id: RowRef,
    pub name: String,
    pub provider: String,
}

/// The models offered and the one a new session starts with.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ModelCatalogue {
    pub rows: Vec<ModelChoice>,
    pub default: Option<RowRef>,
}

/// An agent the instance offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentRow {
    pub id: RowRef,
    pub name: String,
    pub about: Option<String>,
}

/// The agents offered and the one a new session starts with.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AgentCatalogue {
    pub rows: Vec<AgentRow>,
    pub default: Option<RowRef>,
}

/// Where an MCP server runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RunsOn {
    Instance,
    Device,
}

/// How an MCP server stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerState {
    Connecting,
    Connected { tools: u32 },
    Failed { cause: String },
    NeedsSignIn,
    Off,
}

/// An MCP server the session can call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerRow {
    pub id: RowRef,
    pub name: String,
    pub runs: RunsOn,
    pub state: ServerState,
}

/// Who set the policy the device works under.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PolicySource {
    Instance,
    Organisation,
    Project,
    User,
    Default,
}

/// What a tool call does when no rule names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ApprovalDefault {
    #[default]
    Ask,
    Allow,
    Deny,
}

impl ApprovalDefault {
    pub const ALL: [Self; 3] = [Self::Ask, Self::Allow, Self::Deny];
}

/// The governance policy the device works under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyFacts {
    pub source: PolicySource,
    pub by: String,
    // Why: None when the host is not told what an unruled call does.
    pub approval: Option<ApprovalDefault>,
    pub rules: Option<u32>,
}
