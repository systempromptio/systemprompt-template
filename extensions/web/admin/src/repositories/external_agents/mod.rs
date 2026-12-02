//! External-agent (super-agent) catalog repository.
//!
//! Reads `services/external_agents/*.yaml` from disk and exposes a flat list
//! consumable by the admin SSR handler. Distinct from `agents` (A2A agents);
//! the `id` field MUST equal the bridge `HostApp::id()` for the same host.
#![cfg(feature = "governance-ssr")]

use std::path::{Path, PathBuf};

use serde::Deserialize;

const EXTERNAL_AGENTS_DIR: &str = "services/external_agents";

#[derive(Debug, Clone, serde::Serialize)]
pub struct ExternalAgentRow {
    pub id: String,
    pub display_name: String,
    pub kind: String,
    pub enabled: bool,
    pub description: String,
    pub platforms: Vec<String>,
    pub docs_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DiskEntry {
    id: String,
    display_name: String,
    kind: String,
    enabled: bool,
    #[serde(default)]
    description: String,
    #[serde(default)]
    platforms: Vec<String>,
    #[serde(default)]
    docs_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DiskFile {
    #[serde(default)]
    external_agents: std::collections::BTreeMap<String, DiskEntry>,
}


fn resolve_dir() -> PathBuf {
    let primary = Path::new(EXTERNAL_AGENTS_DIR);
    if primary.exists() {
        return primary.to_path_buf();
    }
    if let Ok(cwd) = std::env::current_dir() {
        let candidate = cwd.join(EXTERNAL_AGENTS_DIR);
        if candidate.exists() {
            return candidate;
        }
    }
    primary.to_path_buf()
}
