//! What the messaging member answered, and what its stream said, applied
//! to the Messages state: a stream frame keeps the unread count current
//! whether or not the page is open, and reads what is new in the open
//! thread.

use systemprompt_messaging_wire::{ConversationId, ConversationView, MessageView, StreamFrame};
use systemprompt_ui_views::governance::PageLoad;

use super::super::LiveApp;
use super::super::toasts::SEND_FAILED;
use super::error::MembersError;
use super::messages::{MessagesEffect, MessagesEvent, open, push};
use super::read_failed;

fn newest(app: &LiveApp, id: &ConversationId) -> Option<i64> {
    app.members
        .messages
        .open
        .as_ref()
        .filter(|t| t.id == *id)
        .and_then(|t| t.messages.iter().map(|m| m.seq).max())
}

fn clear_unread(app: &mut LiveApp, id: &ConversationId) {
    let state = &mut app.members.messages;
    let mut cleared = 0;
    if let Some(c) = state.conversations.iter_mut().find(|c| c.id == *id) {
        cleared = u64::try_from(c.unread).unwrap_or(0);
        c.unread = 0;
    }
    state.unread = state.unread.saturating_sub(cleared);
}

fn shown(app: &mut LiveApp, id: &ConversationId, messages: Vec<MessageView>, replace: bool) {
    let state = &mut app.members.messages;
    let Some(thread) = state.open.as_mut().filter(|t| t.id == *id) else {
        return;
    };
    let before = thread.messages.iter().map(|m| m.seq).max();
    if replace {
        thread.messages = messages;
    } else {
        for message in messages {
            if !thread.messages.iter().any(|m| m.id == message.id) {
                thread.messages.push(message);
            }
        }
    }
    thread.messages.sort_by_key(|m| m.seq);
    thread.load = if thread.messages.is_empty() {
        PageLoad::Empty
    } else {
        PageLoad::Ready
    };
    let after = thread.messages.iter().map(|m| m.seq).max();
    clear_unread(app, id);
    if let Some(seq) = after.filter(|seq| replace || Some(*seq) != before) {
        push(
            app,
            MessagesEffect::MarkRead {
                id: id.clone(),
                seq,
            },
        );
    }
}

fn thread_failed(app: &mut LiveApp, id: &ConversationId, cause: &MembersError) {
    if let Some(thread) = app.members.messages.open.as_mut().filter(|t| t.id == *id) {
        thread.load = read_failed(&thread.load, cause);
    }
}

fn step_failed(app: &mut LiveApp, cause: &MembersError) {
    let said = cause.to_string();
    let state = &mut app.members.messages;
    let held = if let Some(thread) = state.open.as_mut() {
        thread.failed = Some(said.clone());
        true
    } else if let Some(form) = state.compose.as_mut() {
        form.failed = Some(said.clone());
        true
    } else {
        false
    };
    if !held {
        app.toast_failure(SEND_FAILED, said, None);
    }
}

fn relist(app: &mut LiveApp) {
    push(app, MessagesEffect::List);
}

fn on_stream(app: &mut LiveApp, frame: StreamFrame) {
    match frame {
        StreamFrame::Ready { unread } => {
            app.members.messages.unread = u64::try_from(unread).unwrap_or(0);
            super::messages::prime(app);
        },
        StreamFrame::Conversation(id) => {
            relist(app);
            if app
                .members
                .messages
                .open
                .as_ref()
                .is_some_and(|t| t.id == id)
            {
                match newest(app, &id) {
                    Some(after) => push(app, MessagesEffect::Since { id, after }),
                    None => push(app, MessagesEffect::Thread(id)),
                }
            }
        },
        StreamFrame::Resync => {
            relist(app);
            if let Some(id) = app.members.messages.open.as_ref().map(|t| t.id.clone()) {
                push(app, MessagesEffect::Thread(id));
            }
        },
    }
}

fn listed(app: &mut LiveApp, mut conversations: Vec<ConversationView>, unread: u64) {
    let state = &mut app.members.messages;
    let mut total = unread;
    if let Some(thread) = state.open.as_ref() {
        let seen = thread.messages.iter().map(|m| m.seq).max().unwrap_or(0);
        if let Some(c) = conversations
            .iter_mut()
            .find(|c| c.id == thread.id && c.last_seq <= seen)
        {
            total = total.saturating_sub(u64::try_from(c.unread).unwrap_or(0));
            c.unread = 0;
        }
    }
    state.load = if conversations.is_empty() {
        PageLoad::Empty
    } else {
        PageLoad::Ready
    };
    state.conversations = conversations;
    state.unread = total;
}

pub fn heard(app: &mut LiveApp, event: MessagesEvent) {
    match event {
        MessagesEvent::Listed(Ok((conversations, unread))) => listed(app, conversations, unread),
        MessagesEvent::Listed(Err(cause)) => {
            let state = &mut app.members.messages;
            state.load = read_failed(&state.load, &cause);
        },
        MessagesEvent::Directory(Ok(directory)) => {
            let state = &mut app.members.messages;
            state.directory = Some(directory);
            state.directory_error = None;
        },
        MessagesEvent::Directory(Err(cause)) => {
            tracing::debug!(error = %cause, "the messaging directory was not read");
            app.members.messages.directory_error = Some(cause);
        },
        MessagesEvent::Thread { id, result } => match result {
            Ok(messages) => shown(app, &id, messages, true),
            Err(cause) => thread_failed(app, &id, &cause),
        },
        MessagesEvent::Since { id, result } => match result {
            Ok(messages) => shown(app, &id, messages, false),
            Err(cause) => tracing::debug!(error = %cause, "new messages were not read"),
        },
        MessagesEvent::Sent { id, result } => {
            let state = &mut app.members.messages;
            let Some(thread) = state.open.as_mut().filter(|t| t.id == id) else {
                return;
            };
            thread.sending = false;
            match result {
                Ok(message) => {
                    let shared = message.card.is_some();
                    if !thread.messages.iter().any(|m| m.id == message.id) {
                        thread.messages.push(message);
                        thread.messages.sort_by_key(|m| m.seq);
                    }
                    thread.load = PageLoad::Ready;
                    if !shared {
                        state.draft.replace_text(String::new());
                        state.attachments.clear();
                    }
                },
                Err(cause) => thread.failed = Some(cause.to_string()),
            }
        },
        MessagesEvent::Marked(result) => {
            if let Err(cause) = result {
                tracing::debug!(error = %cause, "a conversation was not marked read");
            }
        },
        MessagesEvent::Created(result) => created(app, result),
        MessagesEvent::Joined { id, result } => match result {
            Ok(()) => {
                if let Some(browse) = app.members.messages.browse.as_mut() {
                    for channel in browse.channels.iter_mut().filter(|c| c.id == id) {
                        channel.joined = true;
                    }
                }
                relist(app);
                open(app, id);
            },
            Err(cause) => step_failed(app, &cause),
        },
        MessagesEvent::Left { id, result } => match result {
            Ok(()) => {
                let state = &mut app.members.messages;
                state.conversations.retain(|c| c.id != id);
                if state.open.as_ref().is_some_and(|t| t.id == id) {
                    state.open = None;
                }
                relist(app);
            },
            Err(cause) => step_failed(app, &cause),
        },
        MessagesEvent::MemberAdded { result, .. } | MessagesEvent::Refilled { result, .. } => {
            match result {
                Ok(()) => relist(app),
                Err(cause) => step_failed(app, &cause),
            }
        },
        MessagesEvent::Browsed(result) => {
            let Some(browse) = app.members.messages.browse.as_mut() else {
                return;
            };
            match result {
                Ok(channels) => {
                    browse.load = if channels.is_empty() {
                        PageLoad::Empty
                    } else {
                        PageLoad::Ready
                    };
                    browse.channels = channels;
                },
                Err(cause) => browse.load = read_failed(&browse.load, &cause),
            }
        },
        MessagesEvent::Stream(frame) => on_stream(app, frame),
    }
}

fn created(app: &mut LiveApp, result: Result<ConversationView, MembersError>) {
    let state = &mut app.members.messages;
    state.starting = None;
    match result {
        Ok(view) => {
            let id = view.id.clone();
            state.conversations.retain(|c| c.id != id);
            state.conversations.insert(0, view);
            state.compose = None;
            state.group_name.replace_text(String::new());
            relist(app);
            open(app, id);
        },
        Err(cause) => {
            let held = state
                .compose
                .as_mut()
                .filter(|f| f.busy)
                .is_some_and(|form| {
                    form.busy = false;
                    form.failed = Some(cause.to_string());
                    true
                });
            if !held {
                app.toast_failure(SEND_FAILED, cause.to_string(), None);
            }
        },
    }
}
