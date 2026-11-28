//! The host a hook call names decides the vantage point its tool result is
//! stored under: a harness device's call is `hook_harness`, and a call that
//! names no host, or a host this build does not know, has none.

use axum::http::{HeaderMap, HeaderValue};
use systemprompt::identifiers::headers::HOST;
use systemprompt::models::bridge::host::HostKind;
use systemprompt::models::mcp::ExecutionSource;
use systemprompt_web_admin::hook_host::{
    execution_source_label, hook_execution_source, reporting_host, stored_source_label,
};

fn naming(host: &'static str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(HOST, HeaderValue::from_static(host));
    headers
}

#[test]
fn a_harness_call_is_recorded_as_a_harness_hook() {
    let headers = naming("harness");
    assert_eq!(reporting_host(&headers), Some(HostKind::Harness));
    assert_eq!(
        hook_execution_source(&headers),
        Some(ExecutionSource::HookHarness)
    );
    assert_eq!(
        hook_execution_source(&headers).map(ExecutionSource::as_str),
        Some("hook_harness")
    );
}

#[test]
fn every_host_maps_through_the_core_rule() {
    for host in HostKind::ALL {
        assert_eq!(
            hook_execution_source(&naming(host.as_str())),
            Some(ExecutionSource::from_hook_host(host)),
            "{host}"
        );
    }
}

#[test]
fn a_call_naming_no_known_host_has_no_source() {
    assert_eq!(hook_execution_source(&HeaderMap::new()), None);
    assert_eq!(hook_execution_source(&naming("harnes")), None);
    assert_eq!(hook_execution_source(&naming("Harness")), None);
}

#[test]
fn every_stored_source_has_its_own_label() {
    let labels: Vec<&str> = ExecutionSource::ALL
        .into_iter()
        .map(execution_source_label)
        .collect();
    for (i, label) in labels.iter().enumerate() {
        assert!(!labels[..i].contains(label), "{label} is used twice");
    }
    assert_eq!(stored_source_label("hook_harness"), "Harness hook");
    assert_eq!(stored_source_label("hook_opencode"), "OpenCode hook");
}

#[test]
fn a_source_this_build_cannot_parse_is_shown_as_stored() {
    assert_eq!(stored_source_label("hook_future"), "hook_future");
}
