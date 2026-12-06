//! Where a tool result's data is, for a projection to read.
//!
//! Projection paths are rooted at `data_of(result)`: the result's
//! `structuredContent` when it is an object or array, else the result itself.
//! A result read through the instance's MCP proxy carries no
//! `structuredContent`; its data is in a text block, either the whole block
//! or the JSON that follows a prose line (`"0 deals\n{\"deals\":[]}"`). A text
//! block is parsed on every call and cannot be borrowed, so such a result is
//! answered by [`data_owned`]. Text that holds no whole JSON object or array
//! from the first line opening one is not data.

use serde_json::Value;

// JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
pub fn data_of(result: &Value) -> &Value {
    match result.get("structuredContent") {
        Some(data @ (Value::Object(_) | Value::Array(_))) => data,
        _ => result,
    }
}

// JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
pub fn data_owned(result: &Value) -> Value {
    let data = data_of(result);
    if !std::ptr::eq(data, result) {
        return data.clone();
    }
    text_json(result).unwrap_or_else(|| result.clone())
}

// JSON: text a tool returned, parsed as its own JSON data.
fn shaped(text: &str) -> Option<Value> {
    match serde_json::from_str::<Value>(text) {
        Ok(value @ (Value::Object(_) | Value::Array(_))) => Some(value),
        _ => None,
    }
}

// JSON: text a tool returned, parsed as its own JSON data.
pub fn json_in_text(text: &str) -> Option<Value> {
    if let Some(value) = shaped(text.trim()) {
        return Some(value);
    }
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let opens = line.trim_start();
        if opens.starts_with('{') || opens.starts_with('[') {
            return shaped(text[offset..].trim());
        }
        offset += line.len();
    }
    None
}

// JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
fn text_json(result: &Value) -> Option<Value> {
    result
        .get("content")?
        .as_array()?
        .iter()
        .filter(|block| block.get("type").and_then(Value::as_str) == Some("text"))
        .filter_map(|block| block.get("text").and_then(Value::as_str))
        .find_map(json_in_text)
}
