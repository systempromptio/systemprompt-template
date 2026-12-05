//! Read-only explanation of entitlement, delivered catalog content and
//! connection state. Client installation and execution are deliberately never
//! inferred from a heartbeat.

use crate::env::AdminEnv;
#[cfg(feature = "mcp")]
use crate::error::AdminError;
use crate::error::AdminResult;

#[cfg(feature = "mcp")]
use std::sync::Arc;

use serde::Serialize;
use systemprompt::identifiers::UserId;
#[cfg(feature = "mcp")]
use systemprompt::marketplace::{AssembleRequest, ManifestService, MarketplaceCache};

#[cfg(feature = "mcp")]
use crate::marketplace_filter::TemplateMarketplaceFilter;
use crate::repositories::users::access_control::UserMatrix;
use crate::services::connector_accounts;

use super::access_connections::{connection_view, needs_attention};
use crate::repositories::AdminRepositories;

#[derive(Debug, Default, Serialize)]
pub(crate) struct AccessOverview {
    pub catalog_available: bool,
    pub allowed_count: Option<usize>,
    pub workspaces: Vec<WorkspaceView>,
    pub other_workspaces: Vec<WorkspaceView>,
    pub connections_available: bool,
    pub attention_count: Option<usize>,
    pub connections: Vec<ConnectionView>,
    pub device_activity: String,
    pub device_detail: String,
}

#[derive(Debug, Serialize)]
pub(crate) struct WorkspaceView {
    pub id: String,
    pub name: String,
    pub status: String,
    pub tone: &'static str,
    pub reason: String,
    pub plugins: Vec<PluginView>,
}

#[derive(Debug, Serialize)]
pub(crate) struct PluginView {
    pub name: String,
    pub skills: usize,
}

#[derive(Debug, Serialize)]
pub(crate) struct ConnectionView {
    pub name: String,
    pub permission: &'static str,
    pub status: &'static str,
    pub tone: &'static str,
    pub next_step: &'static str,
    pub verified_at: String,
}

impl AccessOverview {
    pub(super) fn set_permissions(&mut self, matrix: Option<&UserMatrix>) {
        let Some(matrix) = matrix else { return };
        let Some(section) = matrix
            .sections
            .iter()
            .find(|s| s.entity_type == "marketplace")
        else {
            if self.catalog_available {
                self.allowed_count = Some(0);
            }
            return;
        };
        let mut included = std::mem::take(&mut self.workspaces);
        for row in &section.rows {
            let allowed = matches!(row.effective.as_str(), "allow" | "warn");
            let plugins = included
                .iter_mut()
                .find(|w| w.id == row.entity_id)
                .map(|w| std::mem::take(&mut w.plugins))
                .unwrap_or_default();
            let status = match (row.effective.as_str(), row.source.layer.as_str()) {
                ("allow", _) => "Allowed",
                ("deny", "user" | "role" | "group" | "project") => "Explicitly denied",
                ("deny", "default") if row.source.detail.contains("not assigned") => "Not assigned",
                ("deny", _) => "Access denied",
                ("warn", _) => "Allowed with warning",
                _ => "Approval pending",
            };
            let source = row
                .source
                .detail
                .strip_suffix(" allow")
                .or_else(|| row.source.detail.strip_suffix(" deny"))
                .unwrap_or(&row.source.detail);
            let reason = match row.source.layer.as_str() {
                "user" => "A rule for this person".to_owned(),
                "default" if allowed => "Included by default".to_owned(),
                "default" if status == "Not assigned" => {
                    "No matching grant for this workspace".to_owned()
                },
                "group" | "role" | "project" => format!(
                    "{} through {}",
                    if allowed { "Allowed" } else { "Denied" },
                    source.replace(':', " ")
                ),
                _ => row.source.detail.clone(),
            };
            let workspace = WorkspaceView {
                id: row.entity_id.clone(),
                name: row.entity_name.clone(),
                status: status.into(),
                tone: if row.effective == "warn" {
                    "warn"
                } else if allowed {
                    "ok"
                } else if status == "Not assigned" {
                    "muted"
                } else {
                    "warn"
                },
                reason,
                plugins,
            };
            if allowed {
                self.workspaces.push(workspace);
            } else {
                self.other_workspaces.push(workspace);
            }
        }
        if self.catalog_available {
            self.allowed_count = Some(self.workspaces.len());
        }
    }
}

pub(super) async fn load(
    env: &AdminEnv,
    repos: &AdminRepositories,
    user_id: &UserId,
) -> AccessOverview {
    let services = env.services();
    let (catalog, connections, runtime) = tokio::join!(
        catalog_content(env, repos, user_id),
        connector_accounts::get_connections(repos, &services, user_id),
        repos.users.get_user_runtime_detail(user_id),
    );
    let mut view = AccessOverview::default();
    match catalog {
        Some(Ok(workspaces)) => {
            view.catalog_available = true;
            view.workspaces = workspaces;
        },
        Some(Err(e)) => tracing::warn!(error = %e, "user access: included content unavailable"),
        None => {},
    }
    match connections {
        Ok(snapshot) => {
            view.connections_available = true;
            view.attention_count = Some(
                snapshot
                    .connections
                    .iter()
                    .filter(|c| c.entitled && needs_attention(c))
                    .count(),
            );
            view.connections = snapshot.connections.iter().map(connection_view).collect();
        },
        Err(e) => tracing::warn!(error = %e, "user access: connections unavailable"),
    }
    match runtime {
        Ok(runtime) => {
            view.device_activity = runtime.last_heartbeat_at.map_or_else(
                || "Not verified".to_owned(),
                |t| super::view::stamp(Some(t)),
            );
            view.device_detail = match runtime.last_hostname {
                Some(host) => format!(
                    "{} · {} · bridge {}",
                    host,
                    runtime.last_os.unwrap_or_default(),
                    runtime.last_bridge_version.unwrap_or_default()
                ),
                None => "No device has reported activity".to_owned(),
            };
        },
        Err(e) => {
            tracing::warn!(error = %e, "user access: device activity unavailable");
            "Unable to load".clone_into(&mut view.device_activity);
        },
    }
    view
}

#[cfg(feature = "mcp")]
async fn catalog_content(
    env: &AdminEnv,
    repos: &AdminRepositories,
    user_id: &UserId,
) -> Option<AdminResult<Vec<WorkspaceView>>> {
    Some(included_content(env, repos, user_id).await)
}

#[cfg(not(feature = "mcp"))]
fn catalog_content(
    _env: &AdminEnv,
    _pool: &AdminRepositories,
    _user_id: &UserId,
) -> std::future::Ready<Option<AdminResult<Vec<WorkspaceView>>>> {
    std::future::ready(None)
}

#[cfg(feature = "mcp")]
async fn included_content(
    env: &AdminEnv,
    repos: &AdminRepositories,
    user_id: &UserId,
) -> AdminResult<Vec<WorkspaceView>> {
    let services = env.services();
    let root = crate::handlers::shared::get_services_path(env);
    let url = env.config().api_external_url.clone();
    let filter = TemplateMarketplaceFilter::from_env(Arc::new(repos.clone()), env);
    let cache = MarketplaceCache::default();
    let candidate = ManifestService::assemble_candidate(
        &AssembleRequest {
            services: &services,
            services_root: &root,
            filter: &filter,
            user_id,
            cache: &cache,
        },
        &url,
    )
    .await
    .map_err(AdminError::internal)?;
    let (entries, _) = candidate.into_manifest_parts();
    let mut workspaces = Vec::new();
    for marketplace in entries.marketplaces {
        let mut plugins = Vec::new();
        for id in marketplace.plugin_ids {
            let name = services
                .plugins
                .get(id.as_str())
                .map_or_else(|| id.to_string(), |p| p.name.clone());
            plugins.push(PluginView {
                name,
                skills: entries
                    .skills
                    .iter()
                    .filter(|s| s.plugins.contains(&id))
                    .count(),
            });
        }
        plugins.sort_by(|a, b| a.name.cmp(&b.name));
        workspaces.push(WorkspaceView {
            id: marketplace.id.to_string(),
            name: marketplace.name,
            status: String::new(),
            tone: "ok",
            reason: String::new(),
            plugins,
        });
    }
    Ok(workspaces)
}
