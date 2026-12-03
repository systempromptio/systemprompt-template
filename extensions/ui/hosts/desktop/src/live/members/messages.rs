//! The Messages destination: the team's conversations from the messaging
//! member with their unread counts, the open thread (marked read up to its
//! newest message once shown) and its composer, which can carry the Drive
//! document open in this window as an attachment.

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::business::MessagesIntent;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::governance::PageLoad;

use systemprompt_ui_views::frame::work::DestinationView;

use super::super::{Effect, LiveApp, work};
use super::error::MembersError;
use super::ids::ConversationId;
use super::wire_messages::{ConversationView, MessageView};
use super::{MemberEffect, people, read_failed};

#[derive(Debug, Clone)]
pub enum MessagesEffect {
    List,
    Thread(ConversationId),
    Send {
        id: ConversationId,
        body: String,
        attachments: Vec<DocumentId>,
    },
    MarkRead {
        id: ConversationId,
        seq: i64,
    },
}

#[derive(Debug, Clone)]
pub enum MessagesEvent {
    Listed(Result<(Vec<ConversationView>, u64), MembersError>),
    Thread {
        id: ConversationId,
        result: Result<Vec<MessageView>, MembersError>,
    },
    Sent {
        id: ConversationId,
        result: Result<MessageView, MembersError>,
    },
    Marked(Result<(), MembersError>),
}

/// The conversation shown and where its read and last send stand.
#[derive(Debug, Clone)]
pub struct OpenThread {
    pub id: ConversationId,
    pub load: PageLoad,
    pub messages: Vec<MessageView>,
    pub sending: bool,
    pub failed: Option<String>,
}

#[derive(Debug, Default)]
pub struct MessagesState {
    pub load: PageLoad,
    pub conversations: Vec<ConversationView>,
    pub unread: u64,
    pub open: Option<OpenThread>,
    pub draft: TextEdit,
    pub attachments: Vec<(DocumentId, String)>,
    pub earlier_shown: bool,
}

pub fn read(app: &mut LiveApp) {
    if app.members.messages.conversations.is_empty() {
        app.members.messages.load = PageLoad::Loading;
    }
    app.push(Effect::Members(MemberEffect::Messages(
        MessagesEffect::List,
    )));
    people::ensure(app);
}

// Why: a conversation is opened from elsewhere (a member's Message action, a
// notification) as Messages' own thread, with the list read beside it.
pub fn open_conversation(app: &mut LiveApp, id: ConversationId) {
    work::open_destination(app, DestinationView::Messages);
    open(app, id);
}

// Why: a conversation the caller just started is listed at once, so its
// thread has a title before the list is read again.
pub fn adopt(app: &mut LiveApp, conversation: ConversationView) {
    let state = &mut app.members.messages;
    if state.conversations.iter().any(|c| c.id == conversation.id) {
        return;
    }
    state.conversations.insert(0, conversation);
    state.load = PageLoad::Ready;
}

fn open(app: &mut LiveApp, id: ConversationId) {
    app.members.messages.earlier_shown = false;
    app.members.messages.open = Some(OpenThread {
        id: id.clone(),
        load: PageLoad::Loading,
        messages: Vec::new(),
        sending: false,
        failed: None,
    });
    app.push(Effect::Members(MemberEffect::Messages(
        MessagesEffect::Thread(id),
    )));
}

fn send(app: &mut LiveApp) {
    let state = &mut app.members.messages;
    let body = state.draft.text.trim().to_owned();
    let Some(thread) = state.open.as_mut() else {
        return;
    };
    if body.is_empty() || thread.sending {
        return;
    }
    thread.sending = true;
    thread.failed = None;
    let effect = MessagesEffect::Send {
        id: thread.id.clone(),
        body,
        attachments: state.attachments.iter().map(|(id, _)| id.clone()).collect(),
    };
    app.push(Effect::Members(MemberEffect::Messages(effect)));
}

// Why: the document open in this window's Drive goes with the next message.
fn attach(app: &mut LiveApp) {
    let Some(open) = app.drive.open.as_ref() else {
        return;
    };
    let (id, name) = (open.id.clone(), open.name.clone());
    let held = &mut app.members.messages.attachments;
    if !held.iter().any(|(held, _)| *held == id) {
        held.push((id, name));
    }
}

pub fn intent(app: &mut LiveApp, intent: MessagesIntent) {
    tracing::debug!(surface = "messages", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    match intent {
        MessagesIntent::Refresh => read(app),
        MessagesIntent::Retry => match app.members.messages.open.as_ref().map(|t| t.id.clone()) {
            Some(id) => open(app, id),
            None => read(app),
        },
        MessagesIntent::Open(row) => open(app, ConversationId::new(row.0)),
        MessagesIntent::CloseThread => {
            app.members.messages.open = None;
            read(app);
        },
        MessagesIntent::Send => send(app),
        MessagesIntent::AttachOpenDocument => attach(app),
        MessagesIntent::ToggleEarlier => {
            let shown = &mut app.members.messages.earlier_shown;
            *shown = !*shown;
        },
        MessagesIntent::RemoveAttachment(row) => {
            app.members
                .messages
                .attachments
                .retain(|(id, _)| id.as_str() != row.0);
        },
    }
}

fn opened(app: &mut LiveApp, id: &ConversationId, result: Result<Vec<MessageView>, MembersError>) {
    let state = &mut app.members.messages;
    let Some(thread) = state.open.as_mut().filter(|t| t.id == *id) else {
        return;
    };
    match result {
        Ok(mut messages) => {
            messages.sort_by_key(|m| m.seq);
            let newest = messages.last().map(|m| m.seq);
            thread.load = if messages.is_empty() {
                PageLoad::Empty
            } else {
                PageLoad::Ready
            };
            thread.messages = messages;
            let mut cleared = 0;
            if let Some(c) = state.conversations.iter_mut().find(|c| c.id == *id) {
                cleared = u64::try_from(c.unread).unwrap_or(0);
                c.unread = 0;
            }
            state.unread = state.unread.saturating_sub(cleared);
            if let Some(seq) = newest {
                let effect = MessagesEffect::MarkRead {
                    id: id.clone(),
                    seq,
                };
                app.push(Effect::Members(MemberEffect::Messages(effect)));
            }
        },
        Err(cause) => thread.load = read_failed(&thread.load, &cause),
    }
}

pub fn heard(app: &mut LiveApp, event: MessagesEvent) {
    match event {
        MessagesEvent::Listed(Ok((conversations, unread))) => {
            let state = &mut app.members.messages;
            state.load = if conversations.is_empty() {
                PageLoad::Empty
            } else {
                PageLoad::Ready
            };
            state.conversations = conversations;
            state.unread = unread;
        },
        MessagesEvent::Listed(Err(cause)) => {
            let state = &mut app.members.messages;
            state.load = read_failed(&state.load, &cause);
        },
        MessagesEvent::Thread { id, result } => opened(app, &id, result),
        MessagesEvent::Sent { id, result } => {
            let state = &mut app.members.messages;
            let Some(thread) = state.open.as_mut().filter(|t| t.id == id) else {
                return;
            };
            thread.sending = false;
            match result {
                Ok(message) => {
                    thread.messages.push(message);
                    thread.load = PageLoad::Ready;
                    state.draft.replace_text(String::new());
                    state.attachments.clear();
                },
                Err(cause) => thread.failed = Some(cause.to_string()),
            }
        },
        MessagesEvent::Marked(result) => {
            if let Err(cause) = result {
                tracing::debug!(error = %cause, "a conversation was not marked read");
            }
        },
    }
}
