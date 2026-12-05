//! Running a bound tool once as the person, through the instance's MCP proxy
//! (`/api/v1/mcp/<server>/mcp`), so governance, scopes and the person's own
//! connector grants apply exactly as on any other call.
//!
//! One streamable-HTTP session: initialize, the initialized notification, one
//! `tools/call`, then the session is closed. A JSON-RPC error or a result
//! marked `isError` comes back as a tool error carrying its text.

use reqwest::Response;
use rmcp::ErrorData as McpError;
use serde_json::{Value, json};

use super::ArtifactsToolset;
use super::drive::{fault, http_failed};

const PROTOCOL: &str = "2025-03-26";

pub(super) fn name_ok<'a>(what: &str, name: &'a str) -> Result<&'a str, McpError> {
    let fits = !name.is_empty()
        && name.len() <= 128
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.');
    if fits {
        return Ok(name);
    }
    Err(McpError::invalid_params(
        format!("{name:?} is not a {what} name"),
        None,
    ))
}

// JSON: protocol boundary: a JSON-RPC reply from the source MCP server
pub(super) fn reply_of(content_type: &str, text: &str) -> Option<Value> {
    if !content_type.contains("text/event-stream") {
        return serde_json::from_str(text).ok();
    }
    text.lines()
        .filter_map(|line| line.strip_prefix("data:"))
        .filter_map(|data| serde_json::from_str::<Value>(data.trim()).ok())
        .rfind(|value| value.get("id").is_some())
}

// JSON: protocol boundary: an MCP CallToolResult read for its error text
pub(super) fn error_text(result: &Value) -> String {
    let texts: Vec<&str> = result
        .get("content")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|block| block.get("text").and_then(Value::as_str))
        .collect();
    if texts.is_empty() {
        return "the tool answered with an error and no text".to_owned();
    }
    texts.join(" ")
}

struct Session<'a> {
    t: &'a ArtifactsToolset,
    bearer: &'a str,
    url: String,
    id: Option<String>,
}

impl Session<'_> {
    // JSON: protocol boundary: a JSON-RPC request to the source MCP server
    async fn post(&mut self, payload: &Value) -> Result<Response, McpError> {
        let mut request = self
            .t
            .http
            .post(&self.url)
            .bearer_auth(self.bearer)
            .header("accept", "application/json, text/event-stream")
            .header("mcp-protocol-version", PROTOCOL)
            .json(payload);
        if let Some(id) = &self.id {
            request = request.header("mcp-session-id", id);
        }
        let response = request
            .send()
            .await
            .map_err(|e| http_failed("the MCP proxy could not be reached", e))?;
        if let Some(id) = response
            .headers()
            .get("mcp-session-id")
            .and_then(|v| v.to_str().ok())
        {
            self.id = Some(id.to_owned());
        }
        if !response.status().is_success() {
            return Err(fault(format!(
                "the MCP proxy refused the call ({})",
                response.status()
            )));
        }
        Ok(response)
    }

    // JSON: protocol boundary: a JSON-RPC request and its reply
    async fn rpc(&mut self, payload: &Value) -> Result<Value, McpError> {
        let response = self.post(payload).await?;
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        let text = response
            .text()
            .await
            .map_err(|e| http_failed("the MCP reply was cut off", e))?;
        let reply =
            reply_of(&content_type, &text).ok_or_else(|| fault("the MCP reply did not parse"))?;
        if let Some(error) = reply.get("error") {
            let message = error
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("unknown error");
            return Err(fault(format!("the tool call failed: {message}")));
        }
        reply
            .get("result")
            .cloned()
            .ok_or_else(|| fault("the MCP reply has no result"))
    }

    async fn close(&self) {
        if let Some(id) = &self.id {
            // Why: discard-ok: closing the session is a courtesy; the proxy expires it
            // anyway.
            let _closed = self
                .t
                .http
                .delete(&self.url)
                .bearer_auth(self.bearer)
                .header("mcp-session-id", id)
                .send()
                .await;
        }
    }
}

// JSON: protocol boundary: the source tool's own input and structured result
pub(super) async fn source_call(
    t: &ArtifactsToolset,
    bearer: &str,
    server: &str,
    tool: &str,
    input: Value,
) -> Result<Value, McpError> {
    let mut session = Session {
        t,
        bearer,
        url: format!("{}/api/v1/mcp/{}/mcp", t.api, name_ok("server", server)?),
        id: None,
    };
    let outcome = async {
        session
            .rpc(
                &json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
                "protocolVersion": PROTOCOL, "capabilities": {},
                "clientInfo": {"name": "systemprompt.io artifacts", "version": "1"}}}),
            )
            .await?;
        session
            .post(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
            .await?;
        let arguments = if input.is_null() { json!({}) } else { input };
        session
            .rpc(&json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call",
                "params": {"name": name_ok("tool", tool)?, "arguments": arguments}}))
            .await
    }
    .await;
    session.close().await;
    let result = outcome?;
    if result.get("isError").and_then(Value::as_bool) == Some(true) {
        return Err(fault(format!(
            "{tool} answered with an error: {}",
            error_text(&result)
        )));
    }
    Ok(result)
}
