//! The JSON island: the artifact as a `<script type="application/json">`
//! element inside its HTML document, and reading it back.
//!
//! The JSON is escaped so no text in it can close the script element or open
//! a comment, and the two line separators JavaScript treats as line ends are
//! written as escapes.

use std::sync::Arc;

use crate::error::WireError;
use crate::page::page;
use crate::validate::validate;
use crate::{ISLAND_ID, KeptArtifact};

pub fn island(a: &KeptArtifact) -> Result<String, WireError> {
    validate(a)?;
    let json = serde_json::to_string(a).map_err(|e| WireError::BadJson(Arc::new(e)))?;
    Ok(format!(
        "<script type=\"application/json\" id=\"{ISLAND_ID}\">{}</script>",
        escape(&json)
    ))
}

pub fn escape(json: &str) -> String {
    let mut out = String::with_capacity(json.len());
    for c in json.chars() {
        match c {
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            other => out.push(other),
        }
    }
    out
}

pub fn encode_html(a: &KeptArtifact) -> Result<String, WireError> {
    page(a)
}

pub fn decode_html(html: &str) -> Result<KeptArtifact, WireError> {
    let marker = format!("id=\"{ISLAND_ID}\"");
    let mut hits = html.match_indices(&marker);
    let (at, _) = hits.next().ok_or(WireError::NoIsland)?;
    if hits.next().is_some() {
        return Err(WireError::TwoIslands);
    }
    let open = html[..at].rfind("<script").ok_or(WireError::NoIsland)?;
    if html[open..at].contains('>') {
        return Err(WireError::NoIsland);
    }
    let start = at + html[at..].find('>').ok_or(WireError::NoIsland)? + 1;
    let end = start + html[start..].find("</script").ok_or(WireError::NoIsland)?;
    let raw: serde_json::Value =
        serde_json::from_str(&html[start..end]).map_err(|e| WireError::BadJson(Arc::new(e)))?;
    if let Some(format) = raw.get("format").and_then(serde_json::Value::as_str)
        && format != crate::FORMAT
    {
        return Err(WireError::WrongFormat(format.to_owned()));
    }
    let artifact: KeptArtifact =
        serde_json::from_value(raw).map_err(|e| WireError::BadJson(Arc::new(e)))?;
    validate(&artifact)?;
    Ok(artifact)
}
