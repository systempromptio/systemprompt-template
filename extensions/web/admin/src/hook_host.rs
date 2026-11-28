//! The host a governance hook call reports from, and the vantage point its
//! tool results are recorded under.
//!
//! A device names its host in `x-systemprompt-host` on every `/hooks/track`
//! and `/hooks/govern` call. The value is a [`HostKind`] id; the execution
//! source a reported tool result is stored under follows from it through
//! [`ExecutionSource::from_hook_host`], so the host vocabulary and the stored
//! `source` vocabulary cannot drift apart. A call that names no host, or a
//! host this build does not know, has no source: the vantage point would be a
//! guess.

use axum::http::HeaderMap;
use systemprompt::identifiers::headers::HOST;
use systemprompt::models::bridge::host::HostKind;
use systemprompt::models::mcp::ExecutionSource;

#[must_use]
pub fn reporting_host(headers: &HeaderMap) -> Option<HostKind> {
    headers.get(HOST)?.to_str().ok()?.parse().ok()
}

#[must_use]
pub fn hook_execution_source(headers: &HeaderMap) -> Option<ExecutionSource> {
    reporting_host(headers).map(ExecutionSource::from_hook_host)
}

#[must_use]
pub const fn execution_source_label(source: ExecutionSource) -> &'static str {
    match source {
        ExecutionSource::InProcess => "In-process",
        ExecutionSource::Proxy => "Proxy tap",
        ExecutionSource::Gateway => "Gateway history",
        ExecutionSource::HookClaudeCode => "Claude Code hook",
        ExecutionSource::HookOpenCode => "OpenCode hook",
        ExecutionSource::HookHarness => "Harness hook",
    }
}

// Why: a stored `source` this build cannot parse was written by a newer
// build; it is shown as stored rather than hidden.
#[must_use]
pub fn stored_source_label(source: &str) -> String {
    ExecutionSource::parse(source).map_or_else(
        || source.to_owned(),
        |parsed| execution_source_label(parsed).to_owned(),
    )
}
