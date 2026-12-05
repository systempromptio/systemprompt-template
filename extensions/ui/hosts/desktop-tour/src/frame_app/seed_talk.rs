//! Seeds for the conversation states: the first session open in the frame
//! with its transcript and composer in each state they can be found in.

use std::path::PathBuf;

use systemprompt_harness::client::screen::session_header::{HeaderState, RunPhase};
use systemprompt_models::session::run::AttachmentInput;
use systemprompt_models::session::{JsonMap, PartBody};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::SendPhase;
use systemprompt_ui_views::docks::{Attempt, DockIntent, DockNotice, DockRequest};
use systemprompt_ui_views::transcript::{Load, RowRef, TranscriptState};

use super::history::{Answer, History, minutes_ago};
use super::parts::{done, obj, text, tool};
use super::seed::{self, session_id};
use super::session::{Conversation, apply_d};
use super::{FrameApp, talks};

const REFUSED: &str = "The instance could not record the answer";
const MARKDOWN: &str = "| Crate | Tests | Time |\n|---|---:|---:|\n| auth | 14 | 8.7 s |\n| store | 52 | 21.4 s |\n\n- The **auth** suite is the slowest per test.\n- `store` runs its migrations first.\n\n```rust\nlet token = req.body().token; // the handler now reads the body, not the query string, so a long line like this one overflows the column\n```\n\nSee [the guide](https://example.com/guide) for the flags.";

pub fn with(transcript: TranscriptState) -> FrameApp {
    let mut app = seed::opened();
    app.talk.transcript = transcript;
    app
}

// Why: a session opened from its stored messages, with the docks holding
// what waits on the person.
pub fn open(history: &History) -> FrameApp {
    let mut app = seed::opened();
    app.talk = Conversation::open(history);
    app
}

pub(super) fn busy(mut app: FrameApp) -> FrameApp {
    if let HeaderState::Ready(h) = &mut app.header {
        h.run = RunPhase::Busy;
    }
    app.talk.composer.phase = SendPhase::Streaming;
    app
}

pub fn ready() -> FrameApp {
    with(talks::ready())
}

pub fn loading() -> FrameApp {
    with(TranscriptState::default())
}

pub fn streaming() -> FrameApp {
    busy(with(talks::streaming()))
}

pub fn tool_open() -> FrameApp {
    let mut state = talks::ready();
    let keys = talks::tool_keys(&state);
    state.expanded.extend(keys);
    with(state)
}

pub fn approval() -> FrameApp {
    busy(open(&talks::approval()))
}

// Why: a press on the held request, as the dock's own key would send it.
pub(super) fn press(mut app: FrameApp, intent: fn(RowRef) -> DockIntent) -> FrameApp {
    if let Some(row) = app.talk.dock.head().map(DockRequest::row) {
        apply_d(&mut app, intent(row));
    }
    app
}

pub fn approving() -> FrameApp {
    press(approval(), DockIntent::Approve)
}

// Why: the server refused the answer sent, so it rolls back with the cause.
pub fn approval_refused() -> FrameApp {
    let mut app = approving();
    if let Some(id) = app.talk.dock.head().map(|h| h.id().to_owned()) {
        app.talk.dock.refuse(&id, REFUSED);
    }
    app
}

// Why: the server confirmed the answer, so the request has left the docks
// for its record and the call runs on.
pub fn approval_confirmed() -> FrameApp {
    let mut app = approving();
    app.talk.confirm();
    app
}

pub fn policy() -> FrameApp {
    with(talks::policy())
}

pub fn rule() -> FrameApp {
    with(talks::rule())
}

pub fn error() -> FrameApp {
    with(talks::failed_reply())
}

pub fn failed() -> FrameApp {
    with(TranscriptState {
        load: Load::Failed {
            cause: "The instance did not answer".to_owned(),
        },
        ..TranscriptState::default()
    })
}

// Why: the history stays readable and the notice takes the composer's
// place, saying what is saved and what waits to send.
pub fn offline() -> FrameApp {
    let mut state = talks::ready();
    state.load = Load::Offline;
    let mut app = with(state);
    app.talk.dock.set_notice(DockNotice::Offline {
        saved_at_ms: Some(minutes_ago(2)),
        queued: 2,
        attempt: Attempt::Idle,
    });
    app.talk.sync();
    app
}

pub fn partial() -> FrameApp {
    with(talks::partial())
}

pub fn compacted() -> FrameApp {
    with(talks::compacted())
}

pub fn attachments() -> FrameApp {
    let mut app = ready();
    app.talk.composer.draft = TextEdit::new("Review these two files for the token change.");
    app.talk.composer.attachments = vec![
        AttachmentInput::Path(PathBuf::from("src/auth/login.rs")),
        AttachmentInput::Path(PathBuf::from("tests/login.rs")),
    ];
    app
}

pub fn send_failed() -> FrameApp {
    let mut app = ready();
    app.talk.composer.draft = TextEdit::new("Add a test for an expired token.");
    app.talk.composer.failed("The instance did not answer");
    app
}

pub fn long_prompt() -> FrameApp {
    let mut app = ready();
    let line = "Check every handler under src/auth for the same query string token bug. ";
    app.talk.composer.draft = TextEdit::new(line.repeat(9));
    app
}

pub fn reverted() -> FrameApp {
    let mut app = ready();
    if let HeaderState::Ready(h) = &mut app.header {
        h.reverted = true;
    }
    app
}

// Why: a cold open has to land at the end of a transcript far taller than
// the window.
pub fn long() -> FrameApp {
    with(talks::long().state())
}

pub fn markdown() -> FrameApp {
    let mut c = talks::convo();
    c.user("Which crates have the slowest tests?", &[]);
    c.reply(Answer::done(vec![text(MARKDOWN)], 4_200));
    with(c.state())
}

fn todo(content: &str, status: &str) -> JsonMap {
    obj(&[("content", content), ("status", status)])
}

// Why: a todo list as the todo tool stores it on its part, and a subagent's
// task beside it.
pub fn plan() -> FrameApp {
    let mut c = talks::convo();
    c.user("Plan the session store migration.", &[]);
    let call = c.call();
    let mut meta = JsonMap::new();
    let lines = vec![
        todo("Read the current store schema", "completed"),
        todo("Write the migration", "in_progress"),
        todo("Run the upgrade ladder", "pending"),
    ];
    meta.insert("todos".to_owned(), lines.into());
    c.reply(Answer::done(
        vec![
            tool(
                call,
                "todowrite",
                done(JsonMap::new(), "3 todos", "Plan", meta, 12),
            ),
            PartBody::Subtask {
                agent: "explore".to_owned(),
                prompt: "Find every reader of the session table".to_owned(),
                description: "Find the session table's readers".to_owned(),
                child_session: Some(session_id(2)),
            },
            text("The plan is in place; a subagent is finding the table's readers."),
        ],
        5_100,
    ));
    with(c.state())
}
