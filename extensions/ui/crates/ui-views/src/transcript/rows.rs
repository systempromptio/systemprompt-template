//! The transcript as rows: core's messages and parts flattened, in order, into
//! the rows the list draws, each with a key that stays the same while the row
//! lives. Built by a pure function, so the host rebuilds it when the model
//! changes and the list reads it by index.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

// Why: these five read a plain ToolState and return plain rows, but core
// still keeps them in the harness client; they are the crate's last import
// from it and move to systemprompt-screens with the rest.
use systemprompt_harness::client::screen::transcript::{
    exit_code, metadata_text, output, summarize, todos,
};
use systemprompt_screens::store::{MessageError, MessageWithParts, PartBody};
use systemprompt_screens::transcript::{TodoLine, ToolSummary};

use super::approval::PendingApproval;
use super::{clock, strings};

const DAY_MS: i64 = 86_400_000;

/// A tool call's row: what core says about it and what its body can show.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolRow {
    pub call: String,
    pub summary: ToolSummary,
    pub input: String,
    pub output: Option<String>,
    pub diff: Option<String>,
    pub exit: Option<i64>,
    pub todos: Vec<TodoLine>,
}

/// What one row of the transcript shows.
#[derive(Debug, Clone, PartialEq)]
pub enum RowKind {
    Earlier {
        more: usize,
    },
    Day {
        label: String,
    },
    User {
        text: String,
        files: Vec<String>,
        ago: String,
        at: String,
    },
    Assistant {
        message: String,
        text: String,
        streaming: bool,
    },
    Reasoning {
        text: String,
        streaming: bool,
    },
    Tool(Box<ToolRow>),
    Approval {
        call: String,
    },
    Compacted,
    Error {
        message: String,
        error: MessageError,
    },
    Usage {
        message: String,
        total: u64,
        streaming: bool,
    },
}

/// One row and the key it keeps for its whole life.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub key: String,
    pub kind: RowKind,
}

/// What the rows are built from.
#[derive(Debug, Clone, Copy)]
pub struct Source<'a> {
    pub messages: &'a [MessageWithParts],
    pub approvals: &'a [PendingApproval],
    pub now_ms: i64,
    pub earlier: usize,
}

/// The rows and a version that changes whenever a key moves or changes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TranscriptRows {
    pub rows: Vec<Row>,
    pub version: u64,
}

impl TranscriptRows {
    #[must_use]
    pub fn build(source: Source<'_>) -> Self {
        let rows = rows_from(source);
        let mut hasher = DefaultHasher::new();
        for row in &rows {
            row.key.hash(&mut hasher);
        }
        Self {
            version: hasher.finish(),
            rows,
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    #[must_use]
    pub fn is_streaming(&self) -> bool {
        self.rows.iter().rev().take(4).any(|row| {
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
        })
    }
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
        let id = message.id().as_str().to_owned();
        let day = message.created_at().div_euclid(DAY_MS);
        if last_day != Some(day) {
            last_day = Some(day);
            rows.push(Row {
                key: format!("day-{day}"),
                kind: RowKind::Day {
                    label: strings::day(today - day),
                },
            });
        }
        if message.is_system() {
            continue;
        }
        match message.as_assistant() {
            None => rows.push(user(entry, &id, source.now_ms)),
            Some(reply) => {
                let live = reply.completed_at.is_none() && reply.error.is_none();
                assistant(&mut rows, entry, live, source.approvals);
                if let Some(error) = &reply.error {
                    rows.push(Row {
                        key: format!("{id}-error"),
                        kind: RowKind::Error {
                            message: id.clone(),
                            error: error.clone(),
                        },
                    });
                } else if reply.usage.total() > 0 {
                    rows.push(Row {
                        key: format!("{id}-usage"),
                        kind: RowKind::Usage {
                            message: id.clone(),
                            total: reply.usage.total(),
                            streaming: live,
                        },
                    });
                }
            },
        }
    }
    for approval in source.approvals {
        if !rows.iter().any(|row| is_approval(row, &approval.call)) {
            rows.push(approval_row(&approval.call));
        }
    }
    rows
}

fn is_approval(row: &Row, call: &str) -> bool {
    matches!(&row.kind, RowKind::Approval { call: c } if c == call)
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
            ago: strings::ago(now_ms - entry.message.created_at()),
            at: clock::absolute(entry.message.created_at()),
        },
    }
}

fn assistant(
    rows: &mut Vec<Row>,
    entry: &MessageWithParts,
    live: bool,
    approvals: &[PendingApproval],
) {
    let last = entry.parts.iter().rposition(|part| {
        matches!(
            part.body,
            PartBody::Text { .. } | PartBody::Reasoning { .. }
        )
    });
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
            },
            PartBody::Reasoning { text, .. } if !text.trim().is_empty() || streaming => {
                RowKind::Reasoning {
                    text: text.clone(),
                    streaming,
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
                if approvals.iter().any(|a| a.call == call) {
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
