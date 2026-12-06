//! The pure half of the calls: route paths, request bodies and how an answer
//! is read, kept apart from the transport so they are testable without an
//! instance.

use serde_json::{Value, json};

use super::refusal::{LiveFault, PutFault};

const LIVE: &str = "/api/v1/documents/live-pages/";
const DOCUMENTS: &str = "/api/v1/documents/";
pub const CONTEXT_HEADER: &str = "x-context-id";

fn plain(document: &str) -> bool {
    !document.is_empty()
        && document
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

pub fn live_path(document: &str, tail: &str) -> Option<String> {
    plain(document).then(|| format!("{LIVE}{document}/{tail}"))
}

pub fn content_path(document: &str) -> Option<String> {
    plain(document).then(|| format!("{DOCUMENTS}{document}/content"))
}

// JSON: a live-page route body; it carries an MCP tool input, schema-less.
pub fn decide_body(server: &str, allow: bool) -> Value {
    json!({
        "scope": format!("mcp:{server}"),
        "decision": if allow { "granted" } else { "denied" },
    })
}

// JSON: a live-page route body; it carries an MCP tool input, schema-less.
pub fn approve_body(server: &str, tool: &str, input: &Value) -> Value {
    json!({ "server": server, "tool": tool, "input": input })
}

// Why: no approval travels; core serves the call only as an operator's
// pinned read.
// JSON: a live-page route body; it carries an MCP tool input, schema-less.
pub fn read_body(server: &str, tool: &str, input: &Value) -> Value {
    json!({ "server": server, "tool": tool, "input": input, "cache": false })
}

// JSON: a live-page route body; it carries an MCP tool input, schema-less.
pub fn call_body(server: &str, tool: &str, input: &Value, approval: &Value) -> Value {
    json!({
        "server": server,
        "tool": tool,
        "input": input,
        "approval": approval,
        "cache": false,
    })
}

pub const REAUTH: &str = "reauth";
pub const APPROVAL_REQUIRED: &str = "approval_required";

pub fn needs_approval(fault: &LiveFault) -> bool {
    matches!(fault, LiveFault::Code(code) if code == APPROVAL_REQUIRED)
}

pub fn refusal(status: u16, bytes: &[u8]) -> LiveFault {
    if status == 401 {
        return LiveFault::Code(REAUTH.to_owned());
    }
    serde_json::from_slice::<Value>(bytes)
        .ok()
        .and_then(|body| {
            body.get("error_key")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .map_or(LiveFault::Failed, LiveFault::Code)
}

// JSON: a live-page route answer; it carries an MCP tool result, schema-less.
pub fn answer(status: u16, bytes: &[u8]) -> Result<Value, LiveFault> {
    if status >= 400 {
        return Err(refusal(status, bytes));
    }
    serde_json::from_slice(bytes).map_err(|_undecodable| LiveFault::Failed)
}

// JSON: an MCP tool result, read only for its `isError` flag.
pub fn checked(result: Value) -> Result<Value, LiveFault> {
    if result.get("isError").and_then(Value::as_bool) == Some(true) {
        return Err(LiveFault::ToolError);
    }
    Ok(result)
}

pub fn committed(status: u16, bytes: &[u8]) -> Result<String, PutFault> {
    match status {
        200 | 201 => serde_json::from_slice::<Value>(bytes)
            .ok()
            .and_then(|body| {
                body.pointer("/revision/id")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            })
            .ok_or(PutFault::Refused(LiveFault::Failed)),
        409 => Err(PutFault::Stale(stale_head(bytes))),
        other => Err(PutFault::Refused(refusal(other, bytes))),
    }
}

pub fn stale_head(bytes: &[u8]) -> Option<String> {
    serde_json::from_slice::<Value>(bytes)
        .ok()?
        .pointer("/detail/head_revision")?
        .as_str()
        .map(str::to_owned)
}

pub fn context_header(context: Option<&str>) -> Result<(&'static str, &str), LiveFault> {
    context
        .filter(|c| !c.is_empty())
        .map(|c| (CONTEXT_HEADER, c))
        .ok_or(LiveFault::NoContext)
}
