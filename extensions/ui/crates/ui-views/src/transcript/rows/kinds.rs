//! What a row of the transcript is: its kind, and the key it keeps for its
//! whole life.

use systemprompt_models::session::MessageError;
use systemprompt_models::session::transcript::{TodoLine, ToolSummary};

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
    // Why: an MCP call's server and the tool's own name, as core keeps them
    // in the call's metadata; neither exists before the call runs.
    pub server: Option<String>,
    pub tool: Option<String>,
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
    // Why: a streaming thought keeps the milliseconds it has run, from its
    // part's start to the build, which its header draws (DynWork patch 5).
    Reasoning {
        text: String,
        streaming: bool,
        elapsed_ms: Option<i64>,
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
    // Why: an artifact the agent made or updated, by reference; its body is
    // in the artifact section.
    Artifact {
        id: String,
        title: String,
        kind: systemprompt_models::session::ArtifactKind,
        version: u32,
    },
    Compacted,
    Error {
        message: String,
        error: MessageError,
    },
    // Why: drawn once the reply has finished, never while it streams: the
    // transcript has no clock of its own to tick an elapsed time.
    Usage {
        message: String,
        figures: ReplyFigures,
    },
}

/// What a finished reply took, as the session's data has it: no figure is
/// made up, so one the data lacks is `None` or zero and left unsaid.
///
/// `first_ms` is the time from the reply's start to its first streamed token,
/// as the host saw it arrive; `took_ms` the reply's start to its completion,
/// both as core stamps them; `input` every prompt token, `cached` the share
/// of it read from the provider's cache.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReplyFigures {
    pub first_ms: Option<i64>,
    pub took_ms: Option<i64>,
    pub input: u64,
    pub cached: u64,
    pub output: u64,
}

impl ReplyFigures {
    #[must_use]
    pub const fn has_tokens(&self) -> bool {
        self.input > 0 || self.output > 0
    }
}

/// One row and the key it keeps for its whole life.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub key: String,
    pub kind: RowKind,
}
