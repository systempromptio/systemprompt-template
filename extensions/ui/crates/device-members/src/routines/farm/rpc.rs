//! The JSON-RPC envelope of an MCP `tools/call`: the request body and the
//! answer.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use serde::{Deserialize, Serialize};

// JSON: a tool's arguments and structured answer are objects whose shape the
// tool owns; the client types them at its own edge (`FarmClient`).
use serde_json::{Map, Value};

use super::error::FarmError;
use super::wire::FarmFault;

pub const MCP_PROTOCOL: &str = "2025-06-18";

#[derive(Serialize)]
struct FarmCallRequest<'a> {
    jsonrpc: &'static str,
    id: u64,
    method: &'static str,
    params: FarmCallParams<'a>,
}

#[derive(Serialize)]
struct FarmCallParams<'a> {
    name: &'a str,
    // JSON: the tool's arguments object.
    arguments: &'a Map<String, Value>,
}

#[derive(Deserialize)]
struct FarmEnvelope {
    // JSON: a JSON-RPC id is a number or a string.
    #[serde(default)]
    id: Option<Value>,
    #[serde(default)]
    result: Option<FarmCallResult>,
    #[serde(default)]
    error: Option<serde::de::IgnoredAny>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FarmCallResult {
    #[serde(default)]
    structured_content: Option<Map<String, Value>>,
    #[serde(default)]
    content: Vec<FarmContent>,
    #[serde(default)]
    is_error: bool,
}

#[derive(Deserialize)]
struct FarmContent {
    #[serde(rename = "type")]
    kind: FarmContentKind,
    #[serde(default)]
    text: Option<String>,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum FarmContentKind {
    Text,
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
struct FarmFaultBody {
    error: FarmFault,
}

// JSON: the arguments object of one tool call.
pub(crate) fn request_body(id: u64, tool: &str, arguments: &Map<String, Value>) -> Vec<u8> {
    let request = FarmCallRequest {
        jsonrpc: "2.0",
        id,
        method: "tools/call",
        params: FarmCallParams {
            name: tool,
            arguments,
        },
    };
    // Why: discard-ok: a struct of strings and a JSON map always encodes.
    serde_json::to_vec(&request).unwrap_or_default()
}

// JSON: the structured answer of one tool, typed by `FarmClient`.
pub(crate) fn read_answer(
    body: &[u8],
    content_type: &str,
    id: u64,
) -> Result<Map<String, Value>, FarmError> {
    let envelope = if content_type.contains("text/event-stream") {
        from_event_stream(body, id)
    } else {
        serde_json::from_slice::<FarmEnvelope>(body).ok()
    }
    .ok_or(FarmError::Protocol {
        what: "the answer is not a JSON-RPC envelope",
    })?;
    if envelope.error.is_some() {
        return Err(FarmError::Protocol {
            what: "the proxy did not accept the request",
        });
    }
    let result = envelope.result.ok_or(FarmError::Protocol {
        what: "the envelope has no result",
    })?;
    let object = result
        .structured_content
        .or_else(|| text_object(&result.content))
        .unwrap_or_default();
    if !result.is_error {
        return Ok(object);
    }
    let fault =
        serde_json::from_value::<FarmFaultBody>(Value::Object(object)).map_err(|_unreadable| {
            FarmError::Protocol {
                what: "the farm's error is not one this client reads",
            }
        })?;
    Err(FarmError::from_fault(&fault.error))
}

fn from_event_stream(body: &[u8], id: u64) -> Option<FarmEnvelope> {
    let text = String::from_utf8_lossy(body).replace("\r\n", "\n");
    text.split("\n\n")
        .map(|block| {
            block
                .lines()
                .filter_map(|line| line.strip_prefix("data:"))
                .map(str::trim_start)
                .collect::<Vec<_>>()
                .join("\n")
        })
        .filter(|data| !data.is_empty())
        .filter_map(|data| serde_json::from_str::<FarmEnvelope>(&data).ok())
        .find(|envelope| {
            envelope.id.as_ref().and_then(Value::as_u64) == Some(id)
                && (envelope.result.is_some() || envelope.error.is_some())
        })
}

// JSON: a structured answer the tool sent as text content.
fn text_object(content: &[FarmContent]) -> Option<Map<String, Value>> {
    let text = content
        .iter()
        .find(|item| item.kind == FarmContentKind::Text)?
        .text
        .as_deref()?;
    serde_json::from_str(text).ok()
}
