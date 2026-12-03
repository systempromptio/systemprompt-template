//! The declaration: the `gateway.routes:` sequence of
//! `services/ai/gateway.yaml`, in file order.
//!
//! Read from the baked services tree — the file the editor writes and core
//! boots from — and hashed on the parsed routes so a comment or whitespace
//! edit is not a drift. Every field core's `GatewayRoute` carries is part of
//! the hash.

use std::path::Path;

use serde_yaml::Value;
use sha2::{Digest, Sha256};

use crate::error::{AdminError, AdminResult};
use crate::repositories::config::gateway::route_from_yaml;
use crate::types::GatewayRouteView;

pub const GATEWAY_FILE: &str = "ai/gateway.yaml";

#[derive(Debug, Clone)]
pub struct DeclaredRoute {
    pub route: GatewayRouteView,
}

#[derive(Debug, Clone, Default)]
pub struct DeclaredRoutes {
    pub routes: Vec<DeclaredRoute>,
}

// Why: the canonical line for one route — the same function keys the hash
// and the drift comparison, so the two cannot disagree about what counts.
// Core's serialisation is the canonical form: every field it carries counts.
#[must_use]
pub fn route_fingerprint(route: &GatewayRouteView) -> String {
    // Why: discard-ok: a route that parsed through core's type serialises;
    // an empty string only makes the fingerprint differ
    serde_json::to_string(route).unwrap_or_default()
}

impl DeclaredRoutes {
    #[must_use]
    pub fn declared_hash(&self) -> String {
        let mut hasher = Sha256::new();
        for (i, d) in self.routes.iter().enumerate() {
            hasher.update(format!("route\t{i}\t{}\n", route_fingerprint(&d.route)).as_bytes());
        }
        format!("{:x}", hasher.finalize())
    }

    #[must_use]
    pub fn find(&self, id: &str) -> Option<&DeclaredRoute> {
        self.routes.iter().find(|d| d.route.id.as_str() == id)
    }
}

pub fn parse_declared_routes(yaml: &str) -> Result<DeclaredRoutes, String> {
    let doc: Value = serde_yaml::from_str(yaml).map_err(|e| e.to_string())?;
    let Some(seq) = doc
        .get("gateway")
        .and_then(|g| g.get("routes"))
        .and_then(Value::as_sequence)
    else {
        return Ok(DeclaredRoutes::default());
    };
    let mut routes: Vec<DeclaredRoute> = Vec::with_capacity(seq.len());
    for (i, entry) in seq.iter().enumerate() {
        let route = route_from_yaml(entry).map_err(|e| format!("gateway.routes[{i}]: {e}"))?;
        if routes.iter().any(|d| d.route.id == route.id) {
            return Err(format!("gateway.routes[{i}] repeats id `{}`", route.id));
        }
        routes.push(DeclaredRoute { route });
    }
    Ok(DeclaredRoutes { routes })
}

pub fn load_declared_routes(services_path: &Path) -> AdminResult<DeclaredRoutes> {
    let path = services_path.join(GATEWAY_FILE);
    let yaml = std::fs::read_to_string(&path)
        .map_err(|e| AdminError::invalid("gateway.yaml could not be read", e))?;
    parse_declared_routes(&yaml)
        .map_err(|e| AdminError::invalid("gateway.yaml could not be parsed", e))
}

// Why: the baked tree, not the composed root — the composed root is a
// content-addressed overlay the next refresh replaces, and this is the one
// file the console writes back, so declaration and runtime must be the
// same path.
#[must_use]
pub fn baked_services_path(profile: &systemprompt::manifest::Profile) -> std::path::PathBuf {
    std::path::PathBuf::from(&profile.paths.services)
}

#[must_use]
pub fn gateway_file_path(profile: &systemprompt::manifest::Profile) -> std::path::PathBuf {
    baked_services_path(profile).join(GATEWAY_FILE)
}

pub fn declared_routes_now(
    profile: &systemprompt::manifest::Profile,
) -> AdminResult<DeclaredRoutes> {
    load_declared_routes(&baked_services_path(profile))
}
