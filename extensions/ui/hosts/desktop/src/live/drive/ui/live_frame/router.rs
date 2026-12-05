//! The frame's messages, read strictly: JSON-RPC 2.0 with `ui/initialize`
//! and `tools/call`, bounded in length, anything else answered as unknown;
//! and the replies written back in the same shape.

use serde::{Deserialize, Serialize};
// JSON: MCP-protocol boundary, a tool's arguments and result are schema-less.
use serde_json::Value;
use systemprompt_identifiers::{McpServerId, McpToolName};

// Why: the longest message a frame may send; a longer one is dropped.
pub(crate) const LONGEST_MESSAGE: usize = 64 * 1024;
const VERSION: &str = "2.0";
pub(crate) const PROTOCOL: &str = "governance-live/1";

pub(crate) const UNKNOWN: i32 = -32601;
pub(crate) const FAILED: i32 = -32000;
pub(crate) const DENIED: i32 = -32001;
pub(crate) const LIMIT: i32 = -32002;
pub(crate) const UNDECLARED: i32 = -32003;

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
    Unknown { id: u64 },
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
    id: u64,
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
    let incoming: Incoming = serde_json::from_str(payload).ok()?;
    if incoming.jsonrpc != VERSION {
        return None;
    }
    let id = incoming.id;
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
}

#[must_use]
pub(crate) fn reply<T: Serialize>(id: u64, result: &T) -> String {
    let reply = Reply {
        jsonrpc: VERSION,
        id,
        result: Some(result),
        error: None,
    };
    // Why: discard-ok: a reply of plain fields always serialises.
    serde_json::to_string(&reply).unwrap_or_default()
}

#[must_use]
pub(crate) fn refuse(id: u64, code: i32, message: &str) -> String {
    let reply: Reply<'_, Value> = Reply {
        jsonrpc: VERSION,
        id,
        result: None,
        error: Some(ReplyError { code, message }),
    };
    // Why: discard-ok: a reply of plain fields always serialises.
    serde_json::to_string(&reply).unwrap_or_default()
}
