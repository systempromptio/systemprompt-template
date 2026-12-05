//! What a kept artifact's live page may call, derived from its binding and
//! actions, and the live-page manifest written for it.
//!
//! The manifest has the shape of the live-page capabilities core reads at the
//! pin (`{"mcp":{"servers":[{"server","tools"}]}}`); `{}` clears a page's
//! manifest. Refresh on open needs a host that runs the binding when the page
//! opens, so `on_open` reports the wish and the host decides.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use crate::KeptArtifact;
use crate::action::ActionRun;
use crate::binding::Refresh;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Capabilities {
    pub servers: Vec<ServerTools>,
    pub refresh: bool,
    pub on_open: bool,
    pub actions: Vec<String>,
    pub prompts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerTools {
    pub server: String,
    pub tools: Vec<String>,
}

pub fn capabilities(a: &KeptArtifact) -> Capabilities {
    let mut servers: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    if let Some(binding) = &a.binding {
        servers
            .entry(binding.server.as_str())
            .or_default()
            .insert(binding.tool.as_str());
    }
    let mut actions = Vec::new();
    let mut prompts = Vec::new();
    for action in &a.actions {
        match &action.run {
            ActionRun::Tool { server, tool, .. } => {
                servers
                    .entry(server.as_str())
                    .or_default()
                    .insert(tool.as_str());
                actions.push(action.id.clone());
            },
            ActionRun::Prompt { .. } => prompts.push(action.id.clone()),
        }
    }
    Capabilities {
        servers: servers
            .into_iter()
            .map(|(server, tools)| ServerTools {
                server: server.to_owned(),
                tools: tools.into_iter().map(str::to_owned).collect(),
            })
            .collect(),
        refresh: a.binding.is_some(),
        on_open: a
            .binding
            .as_ref()
            .is_some_and(|b| b.freshness.refresh == Refresh::OnOpen),
        actions,
        prompts,
    }
}

// JSON: the live-page manifest is read by the artifact page's script.
pub fn manifest(a: &KeptArtifact) -> Value {
    let found = capabilities(a);
    if found.servers.is_empty() {
        return json!({});
    }
    let servers: Vec<Value> = found
        .servers
        .iter()
        .map(|entry| json!({ "server": entry.server, "tools": entry.tools }))
        .collect();
    json!({ "mcp": { "servers": servers } })
}
