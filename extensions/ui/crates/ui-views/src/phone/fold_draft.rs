//! The fold's working shape: messages in order, each with its parts, built
//! up from a conversation's records or a run's events before the store's
//! ids are made for them (`transcript_fold`). A tool call is found by its
//! id wherever it was started, so its arguments, end and result land on it.

use systemprompt_mobile::{
    AgUiEvent, ChatMessage, HeldCall, MessageRole, SentMessage, ToolActivity,
};

use super::fold_times::{Times, shown};
use super::transcript_fold::thought;

#[derive(Debug, Clone)]
pub(super) struct DraftTool {
    pub id: String,
    pub name: String,
    pub arguments: String,
    pub finished: bool,
    pub output: Option<String>,
    pub held: bool,
    pub at_ms: i64,
    pub ended_ms: Option<i64>,
}

#[derive(Debug, Clone)]
pub(super) enum DraftPart {
    Text(String),
    Reasoning(String),
    File { name: String, mime: String },
    Tool(DraftTool),
}

impl DraftPart {
    pub(super) const fn at_ms(&self, message: i64) -> i64 {
        match self {
            Self::Tool(tool) => tool.at_ms,
            _ => message,
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct DraftMessage {
    pub key: String,
    pub user: bool,
    pub at_ms: i64,
    pub done_ms: Option<i64>,
    pub error: Option<String>,
    pub parts: Vec<DraftPart>,
}

#[derive(Debug, Default)]
pub(super) struct Draft {
    pub agent: String,
    pub messages: Vec<DraftMessage>,
    pub reasoning: Vec<(String, String)>,
    last_ms: i64,
}

impl Draft {
    pub(super) fn new(agent: &str) -> Self {
        Self {
            agent: agent.to_owned(),
            ..Self::default()
        }
    }

    // Why: a record with no time of its own is placed at the last time
    // seen, so the day it is grouped under never runs backwards.
    fn when(&mut self, at: Option<i64>) -> i64 {
        let at = at.unwrap_or(self.last_ms).max(self.last_ms);
        self.last_ms = at;
        at
    }

    fn open(&mut self, key: String, user: bool, at_ms: i64) -> &mut DraftMessage {
        let found = self.messages.iter().position(|m| m.key == key);
        let index = found.unwrap_or_else(|| {
            self.messages.push(DraftMessage {
                key,
                user,
                at_ms,
                done_ms: None,
                error: None,
                parts: Vec::new(),
            });
            self.messages.len() - 1
        });
        &mut self.messages[index]
    }

    // Why: a tool call or a failure belongs to the reply in progress; with
    // none, a reply is opened for it.
    fn reply(&mut self, at_ms: i64) -> &mut DraftMessage {
        let open = self.messages.last().is_some_and(|m| !m.user);
        if !open {
            let key = format!("reply-{}", self.messages.len());
            return self.open(key, false, at_ms);
        }
        let last = self.messages.len() - 1;
        &mut self.messages[last]
    }

    pub(super) fn sent(&mut self, sent: &SentMessage, at_ms: i64) {
        let at = self.when(Some(at_ms));
        let key = format!("sent-{}", self.messages.len());
        let message = self.open(key, true, at);
        message.parts.push(DraftPart::Text(sent.text.clone()));
        for file in &sent.attachments {
            message.parts.push(DraftPart::File {
                name: file.name.clone(),
                mime: file.mime.clone(),
            });
        }
        message.done_ms = Some(at);
    }

    pub(super) fn message(&mut self, record: &ChatMessage, times: &Times) {
        let id = record.message_id.as_str().to_owned();
        let at = self.when(times.started.get(&id).copied());
        let user = match record.role {
            MessageRole::User => true,
            MessageRole::Assistant => false,
            // Why: the system's prompt is not the conversation, and a tool's
            // message is its result, which is drawn on its call.
            MessageRole::System | MessageRole::Tool => return,
        };
        let thought = self
            .reasoning
            .iter()
            .find(|(of, _)| *of == id)
            .map(|(_, text)| text.clone());
        let done = record
            .complete
            .then(|| times.ended.get(&id).copied().unwrap_or(at));
        let message = self.open(id, user, at);
        message.parts.extend(thought.map(DraftPart::Reasoning));
        message.parts.push(DraftPart::Text(record.text.clone()));
        message.done_ms = done;
    }

    pub(super) fn tool(&mut self, record: &ToolActivity, times: &Times) {
        let id = record.tool_call_id.as_str().to_owned();
        let at = self.when(times.started.get(&id).copied());
        let tool = DraftTool {
            name: record.name.clone(),
            arguments: record.arguments.clone(),
            finished: record.finished,
            output: times.outputs.get(&id).cloned(),
            held: false,
            at_ms: at,
            ended_ms: times.ended.get(&id).copied(),
            id,
        };
        self.reply(at).parts.push(DraftPart::Tool(tool));
    }

    // Why: a held call names its tool, not its call; the latest unfinished
    // call of that tool is the one it holds, and takes the held call's id
    // so its approval is drawn under it.
    pub(super) fn hold(&mut self, calls: &[HeldCall]) {
        for call in calls {
            let tool = self
                .messages
                .iter_mut()
                .rev()
                .flat_map(|m| m.parts.iter_mut().rev())
                .find_map(|part| match part {
                    DraftPart::Tool(tool)
                        if tool.name == call.tool && !tool.finished && !tool.held =>
                    {
                        Some(tool)
                    },
                    _ => None,
                });
            if let Some(tool) = tool {
                tool.held = true;
                call.call_id.as_str().clone_into(&mut tool.id);
            }
        }
    }

    fn find_tool(&mut self, id: &str) -> Option<&mut DraftTool> {
        self.messages
            .iter_mut()
            .flat_map(|m| m.parts.iter_mut())
            .find_map(|part| match part {
                DraftPart::Tool(tool) if tool.id == id => Some(tool),
                _ => None,
            })
    }

    pub(super) fn event(&mut self, event: &AgUiEvent, at_ms: i64) {
        let at = self.when(Some(at_ms));
        match event {
            AgUiEvent::TextMessageStart { payload, .. } => {
                let user = payload.role == MessageRole::User;
                self.open(payload.message_id.as_str().to_owned(), user, at);
            },
            AgUiEvent::TextMessageContent { payload, .. } => {
                let message = self.open(payload.message_id.as_str().to_owned(), false, at);
                match message.parts.last_mut() {
                    Some(DraftPart::Text(text)) => text.push_str(&payload.delta),
                    _ => message.parts.push(DraftPart::Text(payload.delta.clone())),
                }
            },
            AgUiEvent::TextMessageEnd { payload, .. } => {
                self.open(payload.message_id.as_str().to_owned(), false, at)
                    .done_ms = Some(at);
            },
            AgUiEvent::ToolCallStart { payload, .. } => {
                let tool = DraftTool {
                    id: payload.tool_call_id.as_str().to_owned(),
                    name: payload.tool_call_name.clone(),
                    arguments: String::new(),
                    finished: false,
                    output: None,
                    held: false,
                    at_ms: at,
                    ended_ms: None,
                };
                let parent = payload
                    .parent_message_id
                    .as_ref()
                    .map(|id| id.as_str().to_owned());
                let message = match parent {
                    Some(id) => self.open(id, false, at),
                    None => self.reply(at),
                };
                message.parts.push(DraftPart::Tool(tool));
            },
            AgUiEvent::ToolCallArgs { payload, .. } => {
                if let Some(tool) = self.find_tool(payload.tool_call_id.as_str()) {
                    tool.arguments.push_str(&payload.delta);
                }
            },
            AgUiEvent::ToolCallEnd { payload, .. } => {
                if let Some(tool) = self.find_tool(payload.tool_call_id.as_str()) {
                    tool.finished = true;
                }
            },
            AgUiEvent::ToolCallResult { payload, .. } => {
                if let Some(tool) = self.find_tool(payload.tool_call_id.as_str()) {
                    tool.finished = true;
                    tool.ended_ms = Some(at);
                    tool.output = Some(shown(payload));
                }
            },
            AgUiEvent::RunError { payload, .. } => {
                let reply = self.reply(at);
                reply.error = Some(payload.message.clone());
                reply.done_ms = Some(at);
            },
            AgUiEvent::RunFinished { .. } => {
                for message in self.messages.iter_mut().filter(|m| m.done_ms.is_none()) {
                    message.done_ms = Some(at);
                }
            },
            AgUiEvent::Custom { payload, .. } => {
                if let Some(words) = thought(payload) {
                    self.reply(at).parts.push(DraftPart::Reasoning(words));
                }
            },
            // Why: run and step marks, state and the message snapshot carry
            // nothing the transcript draws that the events above do not.
            AgUiEvent::RunStarted { .. }
            | AgUiEvent::StepStarted { .. }
            | AgUiEvent::StepFinished { .. }
            | AgUiEvent::StateSnapshot { .. }
            | AgUiEvent::StateDelta { .. }
            | AgUiEvent::MessagesSnapshot { .. } => {},
        }
    }
}
