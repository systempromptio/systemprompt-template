//! The transcript as rows: core's messages and parts flattened, in order, into
//! keyed rows, by a pure function the host reruns when the model changes.

use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};

use systemprompt_screens::store::{AssistantMessage, MessageWithParts, PartBody};
use systemprompt_screens::transcript::{exit_code, metadata_text, output, summarize, todos};

use super::approval_model::ApprovalRecord;

const DAY_MS: i64 = 86_400_000;

mod kinds;

pub use kinds::{ReplyFigures, Row, RowKind, ToolRow};

/// What the rows are built from.
///
/// `records` are the settled approvals, each drawn after its call; `held` the
/// calls whose request the docks hold (the host passes the set it writes to
/// `TranscriptState::held`), each drawn as a waiting line on its call, or on a
/// row of its own when the call has no row yet. `first_tokens` holds, by
/// message id, the milliseconds from a reply's start to its first streamed
/// token as the host saw them; a host that did not watch the stream passes
/// an empty map and the figure is left unsaid.
#[derive(Debug, Clone, Copy)]
pub struct Source<'a> {
    pub messages: &'a [MessageWithParts],
    pub records: &'a [ApprovalRecord],
    pub held: &'a BTreeSet<String>,
    pub first_tokens: &'a BTreeMap<String, i64>,
    pub now_ms: i64,
    pub earlier: usize,
}

/// The rows and a version that changes whenever a key moves or changes.
///
/// `streaming` is true while any reply or thought still streams, wherever
/// its row sits: records and held calls are appended after the reply.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TranscriptRows {
    pub rows: Vec<Row>,
    pub version: u64,
    pub streaming: bool,
}

impl TranscriptRows {
    #[must_use]
    pub fn build(source: Source<'_>) -> Self {
        let rows = rows_from(source);
        let mut hasher = DefaultHasher::new();
        for row in &rows {
            row.key.hash(&mut hasher);
        }
        // Why: a waiting line on a call's row changes that row's height, so
        // the version moves with the held set as well as with the keys.
        for call in source.held {
            call.hash(&mut hasher);
        }
        Self {
            version: hasher.finish(),
            streaming: rows.iter().any(is_streaming),
            rows,
        }
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.rows.len()
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    #[must_use]
    pub const fn is_streaming(&self) -> bool {
        self.streaming
    }
}

const fn is_streaming(row: &Row) -> bool {
    matches!(
        row.kind,
        RowKind::Assistant {
            streaming: true,
            ..
        } | RowKind::Reasoning {
            streaming: true,
            ..
        }
    )
}

#[must_use]
pub fn rows_from(source: Source<'_>) -> Vec<Row> {
    let mut rows = Vec::new();
    if source.earlier > 0 {
        rows.push(Row {
            key: "earlier".to_owned(),
            kind: RowKind::Earlier {
                more: source.earlier,
            },
        });
    }
    let today = source.now_ms.div_euclid(DAY_MS);
    let mut last_day = None;
    for entry in source.messages {
        let message = &entry.message;
        // Why: a system message draws no row, so it opens no day either.
        if message.is_system() {
            continue;
        }
        let id = message.id().as_str().to_owned();
        let day = message.created_at().div_euclid(DAY_MS);
        if last_day != Some(day) {
            last_day = Some(day);
            rows.push(Row {
                key: format!("day-{day}"),
                kind: RowKind::Day {
                    days_ago: today - day,
                },
            });
        }
        match message.as_assistant() {
            None => rows.push(user(entry, &id, source.now_ms)),
            Some(reply) => {
                let live = reply.completed_at.is_none() && reply.error.is_none();
                assistant(&mut rows, entry, live, source.records, source.now_ms);
                if let Some(error) = &reply.error {
                    rows.push(Row {
                        key: format!("{id}-error"),
                        kind: RowKind::Error {
                            message: id.clone(),
                            error: error.clone(),
                        },
                    });
                } else if let Some(figures) = figures(reply, source.first_tokens) {
                    rows.push(Row {
                        key: format!("{id}-usage"),
                        kind: RowKind::Usage {
                            message: id.clone(),
                            figures,
                        },
                    });
                }
            },
        }
    }
    for record in source.records {
        if !rows.iter().any(|row| is_approval(row, &record.call)) {
            rows.push(approval_row(&record.call));
        }
    }
    for call in source.held {
        if !rows.iter().any(|row| is_call(row, call)) {
            rows.push(Row {
                key: format!("held-{call}"),
                kind: RowKind::Held { call: call.clone() },
            });
        }
    }
    rows
}

// Why: core's input already counts every prompt token, cached ones
// included; the cache read is the share of it said beside it. A reply still
// streaming has no caption yet.
fn figures(reply: &AssistantMessage, first_tokens: &BTreeMap<String, i64>) -> Option<ReplyFigures> {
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

fn is_approval(row: &Row, call: &str) -> bool {
    matches!(&row.kind, RowKind::Approval { call: c } if c == call)
}

fn is_call(row: &Row, call: &str) -> bool {
    matches!(&row.kind, RowKind::Tool(tool) if tool.call == call)
}

fn approval_row(call: &str) -> Row {
    Row {
        key: format!("approval-{call}"),
        kind: RowKind::Approval {
            call: call.to_owned(),
        },
    }
}

fn user(entry: &MessageWithParts, id: &str, now_ms: i64) -> Row {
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

fn assistant(
    rows: &mut Vec<Row>,
    entry: &MessageWithParts,
    live: bool,
    records: &[ApprovalRecord],
    now_ms: i64,
) {
    let last = entry.parts.iter().rposition(|part| {
        matches!(
            part.body,
            PartBody::Text { .. } | PartBody::Reasoning { .. }
        )
    });
    let mut agent = Some(entry.message.agent().to_owned()).filter(|a| !a.trim().is_empty());
    for (i, part) in entry.parts.iter().enumerate() {
        let key = part.id.as_str().to_owned();
        let streaming = live && Some(i) == last;
        let kind = match &part.body {
            PartBody::Text {
                text,
                synthetic: false,
            } if !text.trim().is_empty() || streaming => RowKind::Assistant {
                message: entry.message.id().as_str().to_owned(),
                text: text.clone(),
                streaming,
                agent: agent.take(),
            },
            PartBody::Reasoning { text, .. } if !text.trim().is_empty() || streaming => {
                RowKind::Reasoning {
                    text: text.clone(),
                    streaming,
                    elapsed_ms: streaming.then(|| (now_ms - part.created_at).max(0)),
                }
            },
            PartBody::Tool {
                call_id,
                tool,
                state,
            } => {
                let call = call_id.as_str().to_owned();
                rows.push(Row {
                    key,
                    kind: RowKind::Tool(Box::new(ToolRow {
                        summary: summarize(tool, state),
                        input: format!("{:#}", state.input()),
                        output: output(state).map(str::to_owned),
                        diff: metadata_text(state, "diff").map(str::to_owned),
                        exit: exit_code(state),
                        todos: todos(state),
                        call: call.clone(),
                    })),
                });
                if records.iter().any(|r| r.call == call) {
                    rows.push(approval_row(&call));
                }
                continue;
            },
            PartBody::Compaction { .. } => RowKind::Compacted,
            _ => continue,
        };
        rows.push(Row { key, kind });
    }
}
