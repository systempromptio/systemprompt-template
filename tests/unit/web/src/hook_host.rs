//! The host a hook call names decides the vantage point its tool result is
//! stored under: a harness device's call is `hook_harness`, and a call that
//! names no host, or a host the instance's catalog does not hold, has none.

use axum::http::{HeaderMap, HeaderValue};
use systemprompt::identifiers::headers::HOST;
use systemprompt::identifiers::{HostId, HostProductId};
use systemprompt::models::bridge::host::{
    ConfigOwner, HookFamily, HostAppKind, HostCatalog, HostDescriptor, SkillLayout,
};
use systemprompt::models::mcp::ExecutionSource;
use systemprompt_web_admin::hook_host::{
    execution_source_label, hook_execution_source, stored_source_label,
};

fn naming(host: &'static str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(HOST, HeaderValue::from_static(host));
    headers
}

// The catalog an instance declaring the desktop app composes: the bridge's
// hosts and the host-owned `harness`.
fn catalog() -> HostCatalog {
    HostCatalog::bridge_hosts()
        .with(HostDescriptor {
            id: HostId::new("harness"),
            product: HostProductId::new("harness"),
            app_kind: HostAppKind::DesktopApp,
            config_owner: ConfigOwner::Host,
            min_bridge_version: None,
            hook_family: HookFamily::HostOwned,
            skill_layout: SkillLayout::Claude,
        })
        .expect("harness is not a bridge host")
}

#[test]
fn a_harness_call_is_recorded_as_a_harness_hook() {
    let source = hook_execution_source(&naming("harness"), &catalog()).expect("a source");
    assert_eq!(
        Some(&source),
        ExecutionSource::parse("hook_harness").as_ref()
    );
    assert_eq!(source.as_str(), "hook_harness");
}

#[test]
fn every_host_maps_through_the_core_rule() {
    let catalog = catalog();
    for host in catalog.iter() {
        let mut headers = HeaderMap::new();
        headers.insert(
            HOST,
            HeaderValue::from_str(host.id.as_str()).expect("a header value"),
        );
        assert_eq!(
            hook_execution_source(&headers, &catalog),
            Some(ExecutionSource::from_hook_host(host)),
            "{}",
            host.id
        );
    }
}

#[test]
fn a_call_naming_no_known_host_has_no_source() {
    let catalog = catalog();
    assert_eq!(hook_execution_source(&HeaderMap::new(), &catalog), None);
    assert_eq!(hook_execution_source(&naming("harnes"), &catalog), None);
    assert_eq!(hook_execution_source(&naming("Harness"), &catalog), None);
}

#[test]
fn a_host_the_instance_does_not_declare_has_no_source() {
    assert_eq!(
        hook_execution_source(&naming("harness"), &HostCatalog::bridge_hosts()),
        None
    );
}

#[test]
fn every_stored_source_has_its_own_label() {
    let mut sources = ExecutionSource::FIXED.to_vec();
    sources.extend(ExecutionSource::parse("hook_harness"));
    let labels: Vec<String> = sources.iter().map(execution_source_label).collect();
    for (i, label) in labels.iter().enumerate() {
        assert!(!labels[..i].contains(label), "{label} is used twice");
    }
    assert_eq!(stored_source_label("hook_harness"), "Harness hook");
    assert_eq!(stored_source_label("hook_opencode"), "OpenCode hook");
}

#[test]
fn a_source_this_build_cannot_parse_is_shown_as_stored() {
    assert_eq!(stored_source_label("future"), "future");
}
