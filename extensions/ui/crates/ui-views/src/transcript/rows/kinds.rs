//! What a row of the transcript is: its kind, and the key it keeps for its
//! whole life.

use systemprompt_screens::store::MessageError;
use systemprompt_screens::transcript::{TodoLine, ToolSummary};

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
    // Why: the day's distance from today, worded in the reader's language
    // when drawn.
    Day {
        days_ago: i64,
    },
    User {
        text: String,
        files: Vec<String>,
        ago_ms: i64,
        at_ms: i64,
    },
    Assistant {
        message: String,
        text: String,
        streaming: bool,
        agent: Option<String>,
    },
    Reasoning {
        text: String,
        streaming: bool,
    },
    Tool(Box<ToolRow>),
    // Why: a settled approval's record, after its call.
    Approval {
        call: String,
    },
    // Why: a call the docks hold that has no tool row yet; its waiting
    // line stands alone until the call's row arrives.
    Held {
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
