//! The host a hook call names decides the vantage point its tool result is
//! stored under: a harness device's call is `hook_harness` once the catalog
//! declares the harness host, and a call that names no host, or a host the
//! catalog does not hold, has none.

use axum::http::{HeaderMap, HeaderValue};
use systemprompt::identifiers::headers::HOST;
use systemprompt::identifiers::{HostId, HostProductId};
use systemprompt::models::bridge::host::{
    ConfigOwner, HookFamily, HostAppKind, HostCatalog, HostDescriptor, HostKind,
};
use systemprompt::models::mcp::ExecutionSource;
use systemprompt_web_admin::hook_host::{
    execution_source_label, hook_execution_source, reporting_host, stored_source_label,
};

fn naming(host: &'static str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(HOST, HeaderValue::from_static(host));
    headers
}

fn harness() -> HostDescriptor {
    HostDescriptor {
        id: HostId::new("harness"),
        product: HostProductId::new("harness"),
        app_kind: HostAppKind::DesktopApp,
        config_owner: ConfigOwner::Host,
        min_bridge_version: None,
        hook_family: HookFamily::HostOwned,
    }
}

fn catalog() -> HostCatalog {
    HostCatalog::bridge_hosts()
        .with(harness())
        .expect("harness is not a bridge host")
}

#[test]
fn a_harness_call_is_recorded_as_a_harness_hook() {
    let hosts = catalog();
    let headers = naming("harness");
    assert_eq!(reporting_host(&headers, &hosts), Some(&harness()));
    assert_eq!(
        hook_execution_source(&headers, &hosts)
            .as_ref()
            .map(ExecutionSource::as_str),
        Some("hook_harness")
    );
}

#[test]
fn a_harness_call_has_no_source_when_the_catalog_omits_it() {
    assert_eq!(
        hook_execution_source(&naming("harness"), &HostCatalog::bridge_hosts()),
        None
    );
}

#[test]
fn every_bridge_host_maps_through_the_core_rule() {
    let hosts = catalog();
    for host in HostKind::ALL {
        assert_eq!(
            hook_execution_source(&naming(host.as_str()), &hosts),
            Some(ExecutionSource::from_hook_host(&host.descriptor())),
            "{host}"
        );
    }
}

#[test]
fn a_call_naming_no_known_host_has_no_source() {
    let hosts = catalog();
    assert_eq!(hook_execution_source(&HeaderMap::new(), &hosts), None);
    assert_eq!(hook_execution_source(&naming("harnes"), &hosts), None);
    assert_eq!(hook_execution_source(&naming("Harness"), &hosts), None);
}

#[test]
fn every_stored_source_has_its_own_label() {
    let labels: Vec<String> = ExecutionSource::FIXED
        .iter()
        .map(execution_source_label)
        .collect();
    for (i, label) in labels.iter().enumerate() {
        assert!(!labels[..i].contains(label), "{label} is used twice");
    }
    assert_eq!(stored_source_label("hook_harness"), "harness hook");
    assert_eq!(stored_source_label("hook_opencode"), "OpenCode hook");
}

#[test]
fn a_source_this_build_cannot_parse_is_shown_as_stored() {
    assert_eq!(stored_source_label("Hook Future"), "Hook Future");
}
