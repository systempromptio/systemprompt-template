//! The agent's keep, bind and propose results found in the open transcript,
//! each added to the chat's record so the listing reads its document.

use systemprompt_ui_views::transcript::RowKind;

use super::super::super::LiveApp;
use super::KeptRecord;
use super::requests::{save, session_id};

const AGENT_TOOLS: [&str; 3] = ["artifact_keep", "artifact_bind", "artifact_propose_actions"];

pub(crate) fn scan_transcript(app: &mut LiveApp) {
    let Some(session) = session_id(app) else {
        return;
    };
    let found: Vec<KeptRecord> = app
        .transcript
        .rows
        .rows
        .iter()
        .filter_map(|row| match &row.kind {
            RowKind::Tool(tool) => agent_record(tool.tool.as_deref(), tool.output.as_deref()),
            _ => None,
        })
        .collect();
    if found.is_empty() {
        return;
    }
    let chat = app.kept.book.chat_mut(&session);
    let before = chat.items.len();
    for record in found {
        if chat.by_document(&record.document).is_none() {
            chat.upsert(record);
        }
    }
    if chat.items.len() != before {
        save(app);
    }
}

fn agent_record(tool: Option<&str>, output: Option<&str>) -> Option<KeptRecord> {
    let named = tool.is_some_and(|t| AGENT_TOOLS.iter().any(|n| t.ends_with(n)));
    if !named {
        return None;
    }
    let value: serde_json::Value = serde_json::from_str(output?).ok()?;
    let document = value.get("document_id")?.as_str()?.to_owned();
    let title = value
        .get("name")
        .and_then(serde_json::Value::as_str)
        .map(|n| n.trim_end_matches(".html").to_owned())
        .unwrap_or_default();
    Some(KeptRecord {
        document,
        artifact: None,
        title,
        pinned: false,
        revision: value
            .get("revision_id")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned),
    })
}
