//! The host a governance hook call reports from, and the vantage point its
//! tool results are recorded under.
//!
//! A device names its host in `x-systemprompt-host` on every `/hooks/track`
//! and `/hooks/govern` call. The value is a [`HostId`] looked up in the
//! instance's [`HostCatalog`] (the bridge hosts plus every `host_owned`
//! external agent the services manifest declares); the execution source a
//! reported tool result is stored under follows from its descriptor through
//! [`ExecutionSource::from_hook_host`], so the host vocabulary and the stored
//! `source` vocabulary cannot drift apart. A call that names no host, or a
//! host the catalog does not hold, has no source: the vantage point would be a
//! guess.

use axum::http::HeaderMap;
use systemprompt::identifiers::HostId;
use systemprompt::identifiers::headers::HOST;
use systemprompt::models::bridge::host::{HostCatalog, HostDescriptor};
use systemprompt::models::mcp::ExecutionSource;

#[must_use]
pub fn reporting_host<'c>(
    headers: &HeaderMap,
    hosts: &'c HostCatalog,
) -> Option<&'c HostDescriptor> {
    let id = HostId::try_new(headers.get(HOST)?.to_str().ok()?).ok()?;
    hosts.get(&id)
}

#[must_use]
pub fn hook_execution_source(headers: &HeaderMap, hosts: &HostCatalog) -> Option<ExecutionSource> {
    reporting_host(headers, hosts).map(ExecutionSource::from_hook_host)
}

#[must_use]
pub fn execution_source_label(source: &ExecutionSource) -> String {
    match source {
        ExecutionSource::InProcess => "In-process".to_owned(),
        ExecutionSource::Proxy => "Proxy tap".to_owned(),
        ExecutionSource::Gateway => "Gateway history".to_owned(),
        ExecutionSource::HookClaudeCode => "Claude Code hook".to_owned(),
        ExecutionSource::HookOpenCode => "OpenCode hook".to_owned(),
        ExecutionSource::HookHost(hook) => format!("{} hook", hook.host()),
    }
}

// Why: a stored `source` this build cannot parse was written by a newer
// build; it is shown as stored rather than hidden.
#[must_use]
pub fn stored_source_label(source: &str) -> String {
    ExecutionSource::parse(source).map_or_else(
        || source.to_owned(),
        |parsed| execution_source_label(&parsed),
    )
}
