//! Builders for the non-database inputs several suites construct alike.

use std::path::{Path, PathBuf};

use systemprompt::extension::AssetPaths;
use systemprompt::manifest::services::WebConfig;
use systemprompt::models::bridge::manifest::ManagedMcpServer;
use systemprompt_mcp_agent::CliLocation;

use crate::paths::repo_path;

#[must_use]
pub fn web_config() -> WebConfig {
    let raw = std::fs::read_to_string(repo_path("services/web/config.yaml"))
        .expect("the deployment ships a web config");
    serde_yaml::from_str(&raw).expect("services/web/config.yaml deserialises into a WebConfig")
}

#[derive(Debug)]
pub struct FakeAssetPaths {
    storage: PathBuf,
    dist: PathBuf,
}

impl Default for FakeAssetPaths {
    fn default() -> Self {
        Self {
            storage: PathBuf::from("/srv/storage/files"),
            dist: PathBuf::from("/srv/web/dist"),
        }
    }
}

impl AssetPaths for FakeAssetPaths {
    fn storage_files(&self) -> &Path {
        &self.storage
    }

    fn web_dist(&self) -> &Path {
        &self.dist
    }
}

#[must_use]
pub fn mcp_entry(name: &str) -> ManagedMcpServer {
    serde_json::from_value(serde_json::json!({
        "name": name, "url": "https://example.test/mcp",
    }))
    .expect("mcp entry")
}

#[must_use]
pub fn fake_cli(dir: impl AsRef<Path>, body: &str) -> CliLocation {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = dir.as_ref();
    let path = dir.join("systemprompt");
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("write the stand-in CLI");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
        .expect("make the stand-in CLI executable");
    CliLocation {
        bin: path,
        workdir: dir.to_path_buf(),
    }
}
