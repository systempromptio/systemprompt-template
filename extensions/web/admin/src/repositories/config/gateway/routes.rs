//! Route CRUD against the services YAML's `gateway.routes` sequence, and the
//! whole-sequence replace the `gateway_routes` table uses to regenerate it.
//!
//! A route is core's `GatewayRoute`, validated by core's own
//! `GatewayConfig::validate`, so the editor accepts exactly what the
//! loader boots from.

use std::collections::BTreeMap;
use std::path::Path;

use serde_yaml::Value;
use systemprompt::manifest::services::GatewayConfigSpec;
use systemprompt_web_shared::error::MarketplaceError;

use crate::types::GatewayRouteView;

use super::yaml_io::{
    read_gateway_file, route_from_yaml, route_to_yaml, routes_seq_mut, write_gateway_file,
};

fn validate_set(routes: Vec<GatewayRouteView>) -> Result<(), MarketplaceError> {
    let spec = GatewayConfigSpec {
        routes,
        ..GatewayConfigSpec::default()
    };
    spec.resolve()
        .validate()
        .map_err(|e| MarketplaceError::BadRequest(e.to_string()))
}

pub fn validate_route(route: &GatewayRouteView) -> Result<(), MarketplaceError> {
    validate_set(vec![route.clone()])
}

// Why: the form posts every field, so a cleared label arrives as `""`; the
// file and the mirror should carry an absent label, not an empty one.
pub fn normalise_metadata(route: &mut GatewayRouteView) {
    let clean = |v: &mut Option<String>| {
        *v = v
            .as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned);
    };
    clean(&mut route.label);
    clean(&mut route.description);
}

fn file_routes(doc: &mut Value) -> Result<Vec<GatewayRouteView>, MarketplaceError> {
    routes_seq_mut(doc)?
        .iter()
        .map(|v| route_from_yaml(v).map_err(MarketplaceError::from))
        .collect()
}

fn write_routes(
    gateway_path: &Path,
    mut doc: Value,
    routes: &[GatewayRouteView],
) -> Result<(), MarketplaceError> {
    validate_set(routes.to_vec())?;
    let values = routes
        .iter()
        .map(route_to_yaml)
        .collect::<Result<Vec<_>, _>>()?;
    let seq = routes_seq_mut(&mut doc)?;
    seq.clear();
    seq.extend(values);
    write_gateway_file(gateway_path, &doc)
}

pub fn create_route(
    gateway_path: &Path,
    route: &GatewayRouteView,
) -> Result<usize, MarketplaceError> {
    let mut to_insert = route.clone();
    normalise_metadata(&mut to_insert);
    validate_route(&to_insert)?;
    let mut doc = read_gateway_file(gateway_path)?;
    let mut routes = file_routes(&mut doc)?;
    if routes.iter().any(|r| r.id == to_insert.id) {
        return Err(MarketplaceError::BadRequest(format!(
            "route id `{}` already exists",
            to_insert.id
        )));
    }
    routes.push(to_insert);
    let new_index = routes.len() - 1;
    write_routes(gateway_path, doc, &routes)?;
    Ok(new_index)
}

pub fn update_route(
    gateway_path: &Path,
    index: usize,
    route: &GatewayRouteView,
) -> Result<bool, MarketplaceError> {
    let mut merged = route.clone();
    normalise_metadata(&mut merged);
    validate_route(&merged)?;
    let mut doc = read_gateway_file(gateway_path)?;
    let mut routes = file_routes(&mut doc)?;
    let Some(slot) = routes.get_mut(index) else {
        return Ok(false);
    };
    *slot = merged;
    write_routes(gateway_path, doc, &routes)?;
    Ok(true)
}

pub fn delete_route(gateway_path: &Path, index: usize) -> Result<bool, MarketplaceError> {
    let mut doc = read_gateway_file(gateway_path)?;
    {
        let routes = routes_seq_mut(&mut doc)?;
        if index >= routes.len() {
            return Ok(false);
        }
        routes.remove(index);
    }
    write_gateway_file(gateway_path, &doc)?;
    Ok(true)
}

pub fn reorder_routes(gateway_path: &Path, order: &[usize]) -> Result<(), MarketplaceError> {
    let mut doc = read_gateway_file(gateway_path)?;
    {
        let routes = routes_seq_mut(&mut doc)?;
        let n = routes.len();
        if order.len() != n {
            return Err(MarketplaceError::BadRequest(format!(
                "order has {} entries but there are {n} routes",
                order.len()
            )));
        }
        let mut seen = vec![false; n];
        for &i in order {
            if i >= n || seen[i] {
                return Err(MarketplaceError::BadRequest(
                    "order must be a permutation of route indices".into(),
                ));
            }
            seen[i] = true;
        }
        let mut by_index: BTreeMap<usize, Value> =
            std::mem::take(routes).into_iter().enumerate().collect();
        for &i in order {
            if let Some(v) = by_index.remove(&i) {
                routes.push(v);
            }
        }
    }
    write_gateway_file(gateway_path, &doc)?;
    Ok(())
}

// Why: the database → file direction. Every other function here edits one
// route of the file in place; this one makes the file's `routes:` sequence
// equal the given list, which is what the `gateway_routes` table does after
// each console write so the next restart dispatches what the table says.
// The settings above the sequence and the header comment are untouched.
pub fn replace_routes(
    gateway_path: &Path,
    routes: &[GatewayRouteView],
) -> Result<(), MarketplaceError> {
    let doc = read_gateway_file(gateway_path)?;
    write_routes(gateway_path, doc, routes)
}
