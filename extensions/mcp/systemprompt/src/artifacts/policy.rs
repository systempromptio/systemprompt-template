//! The operator's live-pages policy as this toolset reads it: which servers,
//! and on each which tools, a kept artifact may name.
//!
//! Read from `<services>/documents/live-pages.yaml`, the file core's
//! live-page broker reads; a missing or unreadable file closes every server.
//! This view only gives the agent an early refusal it can read; core enforces
//! the policy again on every declaration and call.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Deserialize;

pub(super) const POLICY_FILE: &str = "documents/live-pages.yaml";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct PolicyView {
    servers: BTreeMap<String, Option<BTreeSet<String>>>,
}

#[derive(Debug, Deserialize)]
struct PolicyFile {
    live_pages: Section,
}

#[derive(Debug, Deserialize)]
struct Section {
    #[serde(default)]
    servers: BTreeMap<String, ServerRule>,
}

#[derive(Debug, Deserialize)]
struct ServerRule {
    tools: ToolRule,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum ToolRule {
    Listed(Vec<String>),
    Every(String),
}

pub(super) fn load(services_dir: &Path) -> PolicyView {
    std::fs::read_to_string(services_dir.join(POLICY_FILE))
        .map(|text| parse(&text))
        .unwrap_or_default()
}

pub(super) fn parse(text: &str) -> PolicyView {
    let Ok(file) = serde_yaml::from_str::<PolicyFile>(text) else {
        return PolicyView::default();
    };
    let servers = file
        .live_pages
        .servers
        .into_iter()
        .filter_map(|(server, rule)| match rule.tools {
            ToolRule::Listed(tools) => Some((server, Some(tools.into_iter().collect()))),
            ToolRule::Every(all) if all == "all" => Some((server, None)),
            ToolRule::Every(_) => None,
        })
        .collect();
    PolicyView { servers }
}

impl PolicyView {
    pub(super) fn allows(&self, server: &str, tool: &str) -> bool {
        match self.servers.get(server) {
            Some(None) => true,
            Some(Some(tools)) => tools.contains(tool),
            None => false,
        }
    }

    pub(super) fn refusal(&self, server: &str, tool: &str) -> Option<String> {
        if self.allows(server, tool) {
            return None;
        }
        let open = match self.servers.get(server) {
            Some(Some(tools)) => tools.iter().cloned().collect::<Vec<_>>().join(", "),
            Some(None) => return None,
            None => String::new(),
        };
        Some(if open.is_empty() {
            format!(
                "This instance does not open the {server} server to artifacts \
                 ({POLICY_FILE}). Keep a snapshot instead, or ask an administrator."
            )
        } else {
            format!(
                "This instance does not open {tool} on {server} to artifacts ({POLICY_FILE}). \
                 Tools it opens there: {open}."
            )
        })
    }
}
