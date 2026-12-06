//! The chat's state and how each press and each answer moves it; the
//! runner beside it carries the effects out.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use systemprompt_device::client::ClientError;
use systemprompt_device_members::routines::chats::{
    ChatEventBody, ChatLogEvent, ChatMessageId, ChatPromptRequest, ChatRole, ChatThreadId,
    ChatsError, CloudChatMessage,
};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::scheduled::cloud_chat::{
    CloudChatIntent, CloudChatLine, CloudChatLineKind as K, CloudChatModel, CloudChatPhase as P,
    CloudUnavailable as U, notes_of,
};

use super::lookups::route_missing;

// Why: DynWork waits for Cloud access while the instance gets ready, then
// gives up; a dropped stream is followed again as often before it reads as
// stranded.
pub const TRIES: u32 = 3;
pub const PAUSE: Duration = Duration::from_secs(2);

type Heard<T> = Result<T, Arc<ChatsError>>;

#[derive(Debug, Clone)]
pub enum ChatEffect {
    Load(ChatThreadId),
    Prompt(ChatThreadId, ChatPromptRequest),
    Follow(ChatThreadId, i64),
    Interrupt(ChatThreadId),
    Wake(Duration),
}

#[derive(Debug, Clone)]
pub enum ChatEvent {
    Open(ChatThreadId),
    Loaded(Heard<(Vec<CloudChatMessage>, Vec<ChatLogEvent>)>),
    Accepted(Heard<ChatMessageId>),
    // Why: `true` once the stream has ended.
    Heard(Heard<Vec<ChatLogEvent>>, bool),
    Withdrawn(Heard<()>),
    Unready,
    Due,
    Late,
}

#[derive(Debug, Default)]
pub struct CloudChatDesk {
    pub model: CloudChatModel,
    pub draft: TextEdit,
    pub thread: Option<ChatThreadId>,
    heard: HashSet<String>,
    after: i64,
    last: Option<ChatPromptRequest>,
    waited: u32,
    drops: u32,
}

const fn unavailable(error: &ChatsError) -> P {
    match error {
        error if route_missing(error) => P::Unavailable(U::Withheld),
        ChatsError::NotFound => P::Gone,
        ChatsError::TooManyReplies => P::Unavailable(U::Unpaid),
        ChatsError::Instance(ClientError::Unauthorized { .. }) => P::Unavailable(U::Revoked),
        ChatsError::Instance(_) => P::Unavailable(U::Unreachable),
        _ => P::Unavailable(U::Refused),
    }
}

fn text_of(message: &CloudChatMessage) -> String {
    let parts = message.document.get("parts").and_then(|p| p.as_array());
    parts
        .into_iter()
        .flatten()
        .filter_map(|part| match part.get("type").and_then(|k| k.as_str()) {
            Some("text") => part.get("text").and_then(|t| t.as_str()).map(str::to_owned),
            Some("reasoning") => part
                .get("text")
                .and_then(|t| t.as_str())
                .map(|t| format!("**{}**", t.trim())),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

impl CloudChatDesk {
    pub fn open(&mut self, thread: ChatThreadId) -> Vec<ChatEffect> {
        let locale = self.model.locale;
        *self = Self::default();
        self.model.locale = locale;
        self.thread = Some(thread.clone());
        vec![ChatEffect::Load(thread)]
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.thread.is_some()
    }

    fn push(&mut self, key: &str, kind: K, text: &str) {
        for (at, (kind, text)) in notes_of(text, kind).into_iter().enumerate() {
            let key = format!("{key}-{at}");
            self.model.lines.push(CloudChatLine { key, kind, text });
        }
    }

    pub fn on_intent(&mut self, intent: CloudChatIntent) -> Vec<ChatEffect> {
        let Some(thread) = self.thread.clone() else {
            return Vec::new();
        };
        match intent {
            CloudChatIntent::Back => {
                self.thread = None;
                Vec::new()
            },
            CloudChatIntent::Send => {
                let text = self.draft.text.trim().to_owned();
                if text.is_empty() || !matches!(self.model.phase, P::Ready | P::Stranded) {
                    return Vec::new();
                }
                let id = ChatMessageId::new(format!("msg_{}", uuid::Uuid::new_v4().simple()));
                self.push(id.as_str(), K::Person, &text);
                self.draft = TextEdit::default();
                let prompt = ChatPromptRequest::text(id, text);
                self.last = Some(prompt.clone());
                self.model.phase = P::Replying;
                vec![ChatEffect::Prompt(thread, prompt)]
            },
            CloudChatIntent::Withdraw if self.model.phase == P::Replying => {
                vec![ChatEffect::Interrupt(thread)]
            },
            CloudChatIntent::Retry => match (&self.model.phase, self.last.clone()) {
                (P::Stranded, Some(prompt)) => {
                    self.model.phase = P::Replying;
                    vec![ChatEffect::Prompt(thread, prompt)]
                },
                (P::Unavailable(_) | P::Stranded, _) => self.open(thread),
                _ => Vec::new(),
            },
            CloudChatIntent::Withdraw => Vec::new(),
        }
    }

    fn wait(&mut self, why: P) -> Vec<ChatEffect> {
        if self.waited < TRIES {
            self.waited += 1;
            self.model.phase = P::Waiting {
                attempt: u8::try_from(self.waited).unwrap_or(u8::MAX),
            };
            return vec![ChatEffect::Wake(PAUSE)];
        }
        self.model.phase = why;
        Vec::new()
    }

    fn hear(&mut self, event: &ChatLogEvent, quiet: bool) {
        if !self.heard.insert(event.id.clone()) {
            return;
        }
        self.drops = 0;
        let seq = event.durable.as_ref().map(|d| d.seq);
        self.after = seq.unwrap_or(self.after + 1).max(self.after);
        match event.body() {
            ChatEventBody::ExecutionStarted { .. } => {
                self.model.live.clear();
                self.model.phase = P::Replying;
            },
            ChatEventBody::TextDelta { delta, .. } => {
                self.model.live.push_str(&delta);
                let notes = notes_of(&self.model.live, K::Reply);
                let last = notes.into_iter().rev().find(|(kind, _)| *kind == K::Note);
                self.model.note = last.map(|(_, said)| said);
            },
            ChatEventBody::TextEnded { reply, text } => {
                if !quiet {
                    self.push(reply.as_str(), K::Reply, &text);
                }
                self.model.live.clear();
                self.model.note = None;
            },
            ChatEventBody::ExecutionSucceeded => self.model.phase = P::Ready,
            ChatEventBody::ExecutionFailed { .. } => self.model.phase = P::Stranded,
            ChatEventBody::ExecutionInterrupted => self.settle_withdrawn(),
            ChatEventBody::Other => {},
        }
    }

    fn settle_withdrawn(&mut self) {
        if self.model.phase == P::Replying {
            self.push(&format!("withdrawn-{}", self.after), K::Withdrawn, "-");
            self.model.phase = P::Ready;
            self.model.live.clear();
            self.model.note = None;
        }
    }

    pub fn on_event(&mut self, event: ChatEvent) -> Vec<ChatEffect> {
        let Some(thread) = self.thread.clone() else {
            return match event {
                ChatEvent::Open(thread) => self.open(thread),
                _ => Vec::new(),
            };
        };
        match event {
            ChatEvent::Open(thread) => self.open(thread),
            ChatEvent::Unready => self.wait(P::Unavailable(U::Withheld)),
            ChatEvent::Due if matches!(self.model.phase, P::Waiting { .. }) => {
                vec![ChatEffect::Load(thread)]
            },
            ChatEvent::Due => Vec::new(),
            ChatEvent::Late => {
                self.model.phase = P::Unavailable(U::Unreachable);
                Vec::new()
            },
            ChatEvent::Loaded(Ok((messages, log))) => {
                self.model.lines.clear();
                for message in messages.iter().rev() {
                    let kind = if message.role == ChatRole::User {
                        K::Person
                    } else {
                        K::Reply
                    };
                    self.push(message.id.as_str(), kind, &text_of(message));
                }
                self.model.phase = P::Ready;
                for event in &log {
                    self.hear(event, true);
                }
                if self.model.phase == P::Replying {
                    return vec![ChatEffect::Follow(thread, self.after)];
                }
                Vec::new()
            },
            ChatEvent::Loaded(Err(error)) if matches!(*error, ChatsError::Instance(_)) => {
                self.wait(unavailable(&error))
            },
            ChatEvent::Loaded(Err(error)) | ChatEvent::Accepted(Err(error)) => {
                if matches!(*error, ChatsError::Busy) {
                    self.model.phase = P::Replying;
                    return vec![ChatEffect::Follow(thread, self.after)];
                }
                self.model.phase = unavailable(&error);
                Vec::new()
            },
            ChatEvent::Accepted(Ok(_)) => vec![ChatEffect::Follow(thread, self.after)],
            ChatEvent::Heard(heard, ended) => {
                if let Ok(events) = &heard {
                    for event in events {
                        self.hear(event, false);
                    }
                }
                let dropped = heard.is_err() || ended;
                if !dropped || self.model.phase != P::Replying {
                    return Vec::new();
                }
                self.drops += 1;
                if self.drops > TRIES {
                    self.model.phase = P::Stranded;
                    return Vec::new();
                }
                vec![ChatEffect::Follow(thread, self.after)]
            },
            ChatEvent::Withdrawn(Ok(())) => {
                self.settle_withdrawn();
                Vec::new()
            },
            ChatEvent::Withdrawn(Err(error)) => {
                self.model.phase = unavailable(&error);
                Vec::new()
            },
        }
    }
}
