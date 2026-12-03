//! Gateway YAML read/write and route <-> YAML conversion.
//!
//! All mutation paths funnel through [`read_gateway_file`] /
//! [`write_gateway_file`] so the `gateway` block stays well-formed, and through
//! [`ensure_gateway_mut`] / [`routes_seq_mut`] which lazily create the block
//! and `routes` sequence. A route converts through core's own `GatewayRoute`,
//! so the editor reads and writes exactly the shape the loader accepts.
//!
//! `serde_yaml` round-trips values, not text, so a naive write drops every
//! comment in the file. [`write_gateway_file`] carries the operator's header
//! comment across.

use std::path::Path;

use serde_yaml::{Mapping, Value};
use systemprompt_web_shared::error::MarketplaceError;

use crate::types::GatewayRouteView;

pub fn read_gateway_file(gateway_path: &Path) -> Result<Value, MarketplaceError> {
    let content = std::fs::read_to_string(gateway_path)?;
    let doc: Value = serde_yaml::from_str(&content)?;
    Ok(doc)
}

pub(super) fn write_gateway_file(gateway_path: &Path, doc: &Value) -> Result<(), MarketplaceError> {
    let header = leading_comment_header(gateway_path);
    let yaml_str = format!("{header}{}", serde_yaml::to_string(doc)?);
    std::fs::write(gateway_path, yaml_str)
        .map_err(|e| MarketplaceError::config_file(gateway_path.display().to_string(), e))?;
    Ok(())
}

// Why: the header names the file's purpose and the CLI that edits it. It is
// the only comment block whose position survives a value round-trip, because
// nothing above it can move; inline comments cannot be anchored to a `Value`
// and are lost, which is why the editor writes as little as it can.
fn leading_comment_header(gateway_path: &Path) -> String {
    let Ok(content) = std::fs::read_to_string(gateway_path) else {
        return String::new();
    };
    content
        .lines()
        .take_while(|line| line.trim_start().starts_with('#'))
        .fold(String::new(), |mut acc, line| {
            acc.push_str(line);
            acc.push('\n');
            acc
        })
}

pub fn route_from_yaml(val: &Value) -> Result<GatewayRouteView, serde_yaml::Error> {
    serde_yaml::from_value(val.clone())
}

pub fn route_to_yaml(route: &GatewayRouteView) -> Result<Value, serde_yaml::Error> {
    serde_yaml::to_value(route)
}

pub(super) fn ensure_gateway_mut(doc: &mut Value) -> Result<&mut Mapping, MarketplaceError> {
    let root = doc
        .as_mapping_mut()
        .ok_or_else(|| MarketplaceError::Internal("gateway YAML root is not a mapping".into()))?;
    if !root.contains_key(Value::from("gateway")) {
        root.insert(Value::from("gateway"), Value::Mapping(Mapping::new()));
    }
    root.get_mut(Value::from("gateway"))
        .and_then(Value::as_mapping_mut)
        .ok_or_else(|| MarketplaceError::Internal("gateway block is not a mapping".into()))
}

pub(super) fn routes_seq_mut(doc: &mut Value) -> Result<&mut Vec<Value>, MarketplaceError> {
    let gw = ensure_gateway_mut(doc)?;
    if !gw.contains_key(Value::from("routes")) {
        gw.insert(Value::from("routes"), Value::Sequence(Vec::new()));
    }
    gw.get_mut(Value::from("routes"))
        .and_then(Value::as_sequence_mut)
        .ok_or_else(|| MarketplaceError::Internal("gateway.routes is not a sequence".into()))
}
