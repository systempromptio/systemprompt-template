//! The host a governance hook call reports from, and the vantage point its
//! tool results are recorded under.
//!
//! A device names its host in `x-systemprompt-host` on every `/hooks/track`
//! and `/hooks/govern` call. The value is a host id; only a host the
//! instance's [`HostCatalog`] knows (a bridge host, or a host-owned external
//! agent it declares) names a source, and the execution source a reported tool
//! result is stored under follows from it through
//! [`ExecutionSource::from_hook_host`], so the host vocabulary and the stored
//! `source` vocabulary cannot drift apart. A call that names no host, or a
//! host the catalog does not know, has no source: the vantage point would be a
//! guess.

use axum::http::HeaderMap;
use systemprompt::identifiers::HostId;
use systemprompt::identifiers::headers::HOST;
use systemprompt::models::bridge::host::HostCatalog;
use systemprompt::models::mcp::ExecutionSource;

#[must_use]
pub fn hook_execution_source(
    headers: &HeaderMap,
    catalog: &HostCatalog,
) -> Option<ExecutionSource> {
    let id = HostId::try_new(headers.get(HOST)?.to_str().ok()?).ok()?;
    catalog.get(&id).map(ExecutionSource::from_hook_host)
}

#[must_use]
pub fn execution_source_label(source: &ExecutionSource) -> String {
    match source {
        ExecutionSource::InProcess => "In-process".to_owned(),
        ExecutionSource::Proxy => "Proxy tap".to_owned(),
        ExecutionSource::Gateway => "Gateway history".to_owned(),
        ExecutionSource::HookClaudeCode => "Claude Code hook".to_owned(),
        ExecutionSource::HookOpenCode => "OpenCode hook".to_owned(),
        ExecutionSource::HookHost(hook) => host_label(hook.host().as_str()),
    }
}

// Why: a host-owned host is named by its id, first letter raised, as the
// desktop app ("harness") has always read on this page.
fn host_label(host: &str) -> String {
    let mut letters = host.chars();
    letters.next().map_or_else(
        || "Hook".to_owned(),
        |first| format!("{}{} hook", first.to_uppercase(), letters.as_str()),
    )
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
