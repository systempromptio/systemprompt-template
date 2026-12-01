//! Conversations for the session states, built from core's message and part
//! types the way the engine stores them, on fixed ids and a fixed clock, so
//! every run draws the same rows under the same keys.

use systemprompt_engine::run::denied;
use systemprompt_engine::store::{
    AssistantMessage, CallId, JsonMap, Message, MessageError, MessageErrorKind, MessageId,
    MessageWithParts, Part, PartBody, PartId, SessionId, ToolState, Usage, UserMessage,
};
use systemprompt_engine::tools::PermissionRequest;
use systemprompt_ui_views::docks::DockState;
use systemprompt_ui_views::transcript::{
    ApprovalRecord, Load, Source, TranscriptRows, TranscriptState,
};

use super::session::held_calls;

// Why: midday, so a message a day and a half old falls on the day before
// yesterday by both the calendar and the clock.
pub const NOW: i64 = 1_764_504_000_000;
pub const MODEL: &str = "claude-sonnet";
const AGENT: &str = "build";
const MINUTE: i64 = 60_000;
const DAY: i64 = 86_400_000;

fn fixed<T, E: std::fmt::Display>(parse: fn(&str) -> Result<T, E>, prefix: &str, n: u64) -> T {
    parse(&format!("{prefix}_{n:026x}")).unwrap_or_else(|e| panic!("{e}"))
}

/// One reply as the engine stores it: its parts, whether it finished, the
/// error it ended on and the tokens it used.
pub struct Answer {
    pub parts: Vec<PartBody>,
    pub done: bool,
    pub error: Option<MessageError>,
    pub usage: u64,
}

impl Answer {
    pub const fn done(parts: Vec<PartBody>, usage: u64) -> Self {
        Self {
            parts,
            done: true,
            error: None,
            usage,
        }
    }

    pub const fn live(parts: Vec<PartBody>) -> Self {
        Self {
            parts,
            done: false,
            error: None,
            usage: 0,
        }
    }
}

/// A session's stored messages, the docks holding the requests waiting on
/// it and the records of those already settled.
pub struct History {
    session: SessionId,
    at: i64,
    ids: u64,
    calls: usize,
    pub messages: Vec<MessageWithParts>,
    pub dock: DockState,
    pub records: Vec<ApprovalRecord>,
    pub earlier: usize,
}

impl History {
    pub const fn new(session: SessionId, start: i64) -> Self {
        Self {
            session,
            at: start,
            ids: 0,
            calls: 0,
            messages: Vec::new(),
            dock: DockState::default(),
            records: Vec::new(),
            earlier: 0,
        }
    }

    fn next(&mut self) -> u64 {
        self.ids += 1;
        self.ids
    }

    fn part(&mut self, message: &MessageId, body: PartBody) -> Part {
        let n = self.next();
        Part {
            id: fixed(PartId::parse, PartId::PREFIX, n),
            session_id: self.session.clone(),
            message_id: message.clone(),
            created_at: self.at,
            updated_at: self.at,
            body,
        }
    }

    pub fn user(&mut self, words: &str, files: &[&str]) -> &mut Self {
        let n = self.next();
        let id = fixed(MessageId::parse, MessageId::PREFIX, n);
        let message = UserMessage {
            id: id.clone(),
            session_id: self.session.clone(),
            agent: AGENT.to_owned(),
            model: MODEL.to_owned(),
            system: false,
            created_at: self.at,
        };
        let mut parts = vec![self.part(&id, text(words))];
        for name in files {
            let file = PartBody::File {
                mime: "text/plain".to_owned(),
                name: Some((*name).to_owned()),
                url: format!("file:///work/{name}"),
            };
            parts.push(self.part(&id, file));
        }
        self.at += MINUTE;
        self.messages.push(MessageWithParts {
            message: Message::User(message),
            parts,
        });
        self
    }

    pub fn reply(&mut self, answer: Answer) -> &mut Self {
        let parent = self
            .messages
            .last()
            .map(|m| m.message.id().clone())
            .unwrap_or_else(|| panic!("a reply needs a prompt"));
        let n = self.next();
        let id = fixed(MessageId::parse, MessageId::PREFIX, n);
        let created = self.at;
        self.at += MINUTE;
        let message = AssistantMessage {
            id: id.clone(),
            session_id: self.session.clone(),
            parent_id: parent,
            agent: AGENT.to_owned(),
            model: MODEL.to_owned(),
            system: false,
            error: answer.error,
            usage: Usage {
                input: answer.usage * 3 / 4,
                output: answer.usage / 4,
                ..Usage::default()
            },
            finish: None,
            created_at: created,
            completed_at: answer.done.then_some(self.at),
        };
        let parts = answer
            .parts
            .into_iter()
            .map(|body| self.part(&id, body))
            .collect();
        self.messages.push(MessageWithParts {
            message: Message::Assistant(message),
            parts,
        });
        self
    }

    pub fn call(&mut self) -> CallId {
        self.calls += 1;
        CallId::try_new(format!("call_{}", self.calls)).unwrap_or_else(|e| panic!("{e}"))
    }

    // Why: a permission ask goes to the docks, the only owner of a pending
    // request; `always` is the root an Always answer would widen to.
    pub fn ask(&mut self, call: &CallId, title: &str, pattern: &str, always: &[&str]) -> &mut Self {
        let request = PermissionRequest {
            permission: "read".to_owned(),
            patterns: vec![pattern.to_owned()],
            always: always.iter().map(|s| (*s).to_owned()).collect(),
            title: title.to_owned(),
            metadata: JsonMap::new().into(),
        };
        self.dock.push_approval(call.as_str(), request);
        self
    }

    pub fn rows(&self) -> TranscriptRows {
        let held = held_calls(&self.dock);
        TranscriptRows::build(Source {
            messages: &self.messages,
            records: &self.records,
            held: &held,
            now_ms: NOW,
            earlier: self.earlier,
        })
    }

    pub fn state(&self) -> TranscriptState {
        TranscriptState {
            load: Load::Ready,
            rows: self.rows(),
            records: self.records.clone(),
            held: held_calls(&self.dock),
            ..TranscriptState::default()
        }
    }
}

pub fn text(s: &str) -> PartBody {
    PartBody::Text {
        text: s.to_owned(),
        synthetic: false,
    }
}

pub fn reasoning(s: &str) -> PartBody {
    PartBody::Reasoning {
        text: s.to_owned(),
        provider_data: None,
    }
}

// Why: a tool's input as the model sent it, an object of strings in core's
// own map type.
pub fn obj(pairs: &[(&str, &str)]) -> JsonMap {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).into()))
        .collect()
}

pub fn tool(call: CallId, name: &str, state: ToolState) -> PartBody {
    PartBody::Tool {
        call_id: call,
        tool: name.to_owned(),
        state: Box::new(state),
    }
}

pub fn done(input: JsonMap, output: &str, title: &str, metadata: JsonMap, ms: i64) -> ToolState {
    ToolState::Completed {
        input: input.into(),
        output: output.to_owned(),
        title: title.to_owned(),
        metadata,
        attachments: Vec::new(),
        started: NOW - 3 * MINUTE,
        ended: NOW - 3 * MINUTE + ms,
    }
}

// Why: who stopped the call is core's marker on the stored part: the
// instance's policy or a permission rule, with its reason.
pub fn denied_by(by: &str, input: JsonMap, reason: &str) -> ToolState {
    ToolState::Error {
        input: input.into(),
        error: "denied".to_owned(),
        metadata: obj(&[(denied::KEY, by), (denied::REASON, reason)]),
        started: NOW - MINUTE,
        ended: NOW - MINUTE,
    }
}

pub fn running(input: JsonMap) -> ToolState {
    ToolState::Running {
        input: input.into(),
        title: None,
        metadata: JsonMap::new(),
        started: NOW - 5_000,
    }
}

pub fn pending(input: JsonMap) -> ToolState {
    ToolState::Pending {
        input: input.into(),
    }
}

pub fn error(kind: MessageErrorKind) -> MessageError {
    MessageError {
        kind,
        message: "The provider returned 503 Service Unavailable".to_owned(),
        status: Some(503),
        retryable: true,
    }
}

impl History {
    pub const fn at_minutes_ago(&mut self, n: i64) {
        self.at = minutes_ago(n);
    }
}

pub const fn day_before(start: i64) -> i64 {
    start - DAY - 30 * MINUTE
}

pub const fn minutes_ago(n: i64) -> i64 {
    NOW - n * MINUTE
}
