//! The frame's messages, read strictly: JSON-RPC 2.0 with `ui/initialize`,
//! `tools/call` and the size notification, and the page runtime's
//! governance-live/1 (hello, request, cancel, size), bounded in length,
//! anything else answered as unknown; and the replies written back in the
//! same shape, with the heartbeat a long call sends (dynapps `router.js`).

use serde::{Deserialize, Serialize};
// JSON: MCP-protocol boundary, a tool's arguments and result are schema-less.
use serde_json::Value;
use systemprompt_identifiers::{McpServerId, McpToolName};

// Why: the longest message a frame may send; a longer one is dropped.
pub(crate) const LONGEST_MESSAGE: usize = 64 * 1024;
const VERSION: &str = "2.0";
pub(crate) const PROTOCOL: &str = "governance-live/1";
const APPS_VERSION: &str = "2026-01-26";
const CONTRACT: &str = "0.2.99";
const HOST: &str = "systemprompt.io";
const PROGRESS: &str = "notifications/progress";
const UNENCODED: &str = "the reply did not encode";
// Why: how long a page may wait on one call before it is told it failed.
pub(crate) const BUDGET_MS: u64 = 130_000;
// Why: the tallest a page may say it is, in logical pixels.
const TALLEST: f64 = 1_000_000.0;

pub(crate) const UNKNOWN: i32 = -32601;
pub(crate) const FAILED: i32 = -32000;
pub(crate) const DENIED: i32 = -32001;
pub(crate) const LIMIT: i32 = -32002;
pub(crate) const UNDECLARED: i32 = -32003;
pub(crate) const TIMEOUT: i32 = -32004;

/// One tool call a frame asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameCall {
    pub id: u64,
    pub server: McpServerId,
    pub tool: McpToolName,
    // JSON: MCP Apps JSON-RPC arguments and params are free-form.
    pub arguments: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum FrameMessage {
    Initialize { id: u64 },
    Call(FrameCall),
    Size { height: u32 },
    Runtime(RuntimeMessage),
    Unknown { id: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RuntimeMessage {
    Hello,
    Request { id: u64, ask: RuntimeAsk },
    Cancel { id: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RuntimeAsk {
    Me,
    Can(String),
    State(Option<String>),
    Publish(String),
    Other,
}

// JSON: governance-live/1 request params are free-form per method.
fn ask_of(method: Option<&str>, params: Option<&Value>) -> RuntimeAsk {
    let text = |key: &str| params.and_then(|p| p.get(key)).and_then(Value::as_str);
    match method {
        Some("user.me") => RuntimeAsk::Me,
        Some("user.can") => RuntimeAsk::Can(text("capability").unwrap_or("").to_owned()),
        Some("permissions.state") => RuntimeAsk::State(text("name").map(str::to_owned)),
        Some("artifact.publish") => text("html").map_or(RuntimeAsk::Other, |html| {
            RuntimeAsk::Publish(html.to_owned())
        }),
        _ => RuntimeAsk::Other,
    }
}

#[derive(Deserialize)]
struct Governed {
    governance: String,
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    id: Option<u64>,
    #[serde(default)]
    height: Option<f64>,
    #[serde(default)]
    method: Option<String>,
    // JSON: governance-live/1 request params are free-form per method.
    #[serde(default)]
    params: Option<Value>,
}

#[derive(Deserialize)]
struct SizeParams {
    height: f64,
}

fn height(value: f64) -> Option<u32> {
    (value.is_finite() && value >= 0.0).then(|| value.min(TALLEST).round() as u32)
}

fn governed(payload: &str) -> Option<FrameMessage> {
    let said: Governed = serde_json::from_str(payload).ok()?;
    if said.governance != PROTOCOL {
        return None;
    }
    Some(match (said.kind.as_str(), said.id) {
        ("hello", _) => FrameMessage::Runtime(RuntimeMessage::Hello),
        ("request", Some(id)) => FrameMessage::Runtime(RuntimeMessage::Request {
            id,
            ask: ask_of(said.method.as_deref(), said.params.as_ref()),
        }),
        ("cancel", Some(id)) => FrameMessage::Runtime(RuntimeMessage::Cancel { id }),
        ("size", _) => FrameMessage::Size {
            height: height(said.height?)?,
        },
        _ => return None,
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ToolParams {
    server: McpServerId,
    name: McpToolName,
    // JSON: MCP Apps JSON-RPC arguments and params are free-form.
    #[serde(default)]
    arguments: Option<Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Incoming {
    jsonrpc: String,
    #[serde(default)]
    id: Option<u64>,
    method: String,
    // JSON: MCP Apps JSON-RPC arguments and params are free-form.
    #[serde(default)]
    params: Option<Value>,
}

#[must_use]
pub(crate) fn parse(payload: &str) -> Option<FrameMessage> {
    if payload.len() > LONGEST_MESSAGE {
        return None;
    }
    if let Some(message) = governed(payload) {
        return Some(message);
    }
    let incoming: Incoming = serde_json::from_str(payload).ok()?;
    if incoming.jsonrpc != VERSION {
        return None;
    }
    if incoming.method == "ui/notifications/size-changed" {
        let params: SizeParams = serde_json::from_value(incoming.params?).ok()?;
        return Some(FrameMessage::Size {
            height: height(params.height)?,
        });
    }
    let id = incoming.id?;
    Some(match incoming.method.as_str() {
        "ui/initialize" => FrameMessage::Initialize { id },
        "tools/call" => {
            let params: ToolParams = serde_json::from_value(incoming.params?).ok()?;
            FrameMessage::Call(FrameCall {
                id,
                server: params.server,
                tool: params.name,
                arguments: params.arguments,
            })
        },
        _ => FrameMessage::Unknown { id },
    })
}

#[derive(Serialize)]
struct ReplyError<'a> {
    code: i32,
    message: &'a str,
}

#[derive(Serialize)]
struct Reply<'a, T> {
    jsonrpc: &'static str,
    id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<&'a T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<ReplyError<'a>>,
}

#[derive(Debug, Serialize)]
pub(crate) struct Initialized<'a> {
    pub protocol: &'static str,
    pub servers: Vec<&'a McpServerId>,
    pub calls_left: u32,
    #[serde(rename = "protocolVersion")]
    pub protocol_version: &'static str,
    #[serde(rename = "hostInfo")]
    pub host_info: HostInfo,
    #[serde(rename = "budgetMs")]
    pub budget_ms: u64,
}

#[derive(Debug, Serialize)]
pub(crate) struct HostInfo {
    pub name: &'static str,
    pub version: &'static str,
}

impl<'a> Initialized<'a> {
    #[must_use]
    pub(crate) const fn new(servers: Vec<&'a McpServerId>, calls_left: u32) -> Self {
        Self {
            protocol: PROTOCOL,
            servers,
            calls_left,
            protocol_version: APPS_VERSION,
            host_info: HostInfo {
                name: HOST,
                version: CONTRACT,
            },
            budget_ms: BUDGET_MS,
        }
    }
}

// Why: a reply that does not encode still settles the call: the frame is
// told it failed, as a JSON-RPC error, rather than sent a message it cannot
// read and left waiting out its budget.
fn encoded<T: Serialize>(id: u64, reply: &Reply<'_, T>) -> String {
    serde_json::to_string(reply).unwrap_or_else(|error| {
        tracing::error!(%error, id, "a frame reply did not encode");
        let failed = format!("{{\"code\":{FAILED},\"message\":\"{UNENCODED}\"}}");
        format!("{{\"jsonrpc\":\"{VERSION}\",\"id\":{id},\"error\":{failed}}}")
    })
}

#[must_use]
pub(crate) fn reply<T: Serialize>(id: u64, result: &T) -> String {
    let reply = Reply {
        jsonrpc: VERSION,
        id,
        result: Some(result),
        error: None,
    };
    encoded(id, &reply)
}

#[must_use]
pub(crate) fn refuse(id: u64, code: i32, message: &str) -> String {
    let reply: Reply<'_, ()> = Reply {
        jsonrpc: VERSION,
        id,
        result: None,
        error: Some(ReplyError { code, message }),
    };
    encoded(id, &reply)
}

// Why: a call still running is said to be alive each heartbeat, so the page
// does not give up on it before its budget. Its fields are numbers, so it is
// written directly and cannot fail to encode.
#[must_use]
pub(crate) fn progress(id: u64, beats: u32) -> String {
    let params = format!("{{\"progressToken\":{id},\"progress\":{beats}}}");
    format!("{{\"jsonrpc\":\"{VERSION}\",\"method\":\"{PROGRESS}\",\"params\":{params}}}")
}
