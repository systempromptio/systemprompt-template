//! Where a tool result's data is, for a projection to read.
//!
//! Projection paths are rooted at `data_of(result)`: the result's
//! `structuredContent` when it is an object or array, else the first text
//! content block that parses as JSON, else the result itself. A text block
//! is parsed on every call and cannot be borrowed, so a result whose data
//! is only in a text block is answered by [`data_owned`].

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

// JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
fn text_json(result: &Value) -> Option<Value> {
    result
        .get("content")?
        .as_array()?
        .iter()
        .filter(|block| block.get("type").and_then(Value::as_str) == Some("text"))
        .filter_map(|block| block.get("text").and_then(Value::as_str))
        .find_map(|text| match serde_json::from_str::<Value>(text) {
            Ok(value @ (Value::Object(_) | Value::Array(_))) => Some(value),
            _ => None,
        })
}
