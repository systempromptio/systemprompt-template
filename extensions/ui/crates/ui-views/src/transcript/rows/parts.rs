//! The two rows built from a message alone: what the person wrote, and the
//! caption of a settled reply's figures.

use std::collections::BTreeMap;

use systemprompt_models::session::{AssistantMessage, MessageWithParts, PartBody};

use super::{ReplyFigures, Row, RowKind};

// Why: core's input already counts every prompt token, cached ones
// included; the cache read is the share of it said beside it. A reply still
// streaming has no caption yet.
pub(super) fn figures(
    reply: &AssistantMessage,
    first_tokens: &BTreeMap<String, i64>,
) -> Option<ReplyFigures> {
    let completed = reply.completed_at?;
    let figures = ReplyFigures {
        first_ms: first_tokens.get(reply.id.as_str()).copied(),
        took_ms: Some(completed.saturating_sub(reply.created_at).max(0)),
        input: reply.usage.input,
        cached: reply.usage.cache_read.min(reply.usage.input),
        output: reply.usage.output,
    };
    Some(figures)
}

pub(super) fn user(entry: &MessageWithParts, id: &str, now_ms: i64) -> Row {
    let mut text = String::new();
    let mut files = Vec::new();
    for part in &entry.parts {
        match &part.body {
            PartBody::Text {
                text: t,
                synthetic: false,
            } => {
                if !text.is_empty() {
                    text.push_str("\n\n");
                }
                text.push_str(t);
            },
            PartBody::File { name, url, .. } => {
                files.push(name.clone().unwrap_or_else(|| url.clone()));
            },
            _ => {},
        }
    }
    Row {
        key: id.to_owned(),
        kind: RowKind::User {
            text,
            files,
            ago_ms: now_ms - entry.message.created_at(),
            at_ms: entry.message.created_at(),
        },
    }
}
