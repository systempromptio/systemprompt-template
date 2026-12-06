//! The pure half of the calls: route paths, request bodies and how an answer
//! is read, kept apart from the transport so they are testable without an
//! instance.

use serde_json::{Value, json};

use super::refusal::{LiveFault, PutFault};

const LIVE: &str = "api/v1/documents/live-pages/";
const DOCUMENTS: &str = "api/v1/documents/";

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

pub fn decide_body(server: &str, allow: bool) -> Value {
    json!({
        "scope": format!("mcp:{server}"),
        "decision": if allow { "granted" } else { "denied" },
    })
}

pub fn approve_body(server: &str, tool: &str, input: &Value) -> Value {
    json!({ "server": server, "tool": tool, "input": input })
}

pub fn call_body(server: &str, tool: &str, input: &Value, approval: &Value) -> Value {
    json!({
        "server": server,
        "tool": tool,
        "input": input,
        "approval": approval,
        "cache": false,
    })
}

pub fn refusal(bytes: &[u8]) -> LiveFault {
    serde_json::from_slice::<Value>(bytes)
        .ok()
        .and_then(|body| {
            body.get("error_key")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .map_or(LiveFault::Failed, LiveFault::Code)
}

pub fn answer(status: u16, bytes: &[u8]) -> Result<Value, LiveFault> {
    if status >= 400 {
        return Err(refusal(bytes));
    }
    serde_json::from_slice(bytes).map_err(|_undecodable| LiveFault::Failed)
}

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
            .ok_or(PutFault::Other),
        409 => Err(PutFault::Stale),
        _ => Err(PutFault::Other),
    }
}
