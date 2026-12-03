//! What the messaging member answered, and what its stream said, applied
//! to the Messages state: a stream frame keeps the unread count current
//! whether or not the page is open, and reloads the newest page of the open
//! thread, merged by message id so edits and deletes show and the earlier
//! pages, the scroll and the draft stay.

use systemprompt_messaging_wire::{
    ChannelSummary, ConversationId, ConversationView, MessageView, StreamFrame,
};
use systemprompt_ui_views::business::{ThreadProblem, message_problem_in};
use systemprompt_ui_views::governance::PageLoad;

use super::super::LiveApp;
use super::super::toasts::SEND_FAILED;
use super::error::MembersError;
use super::messages::{MessagesEffect, MessagesEvent, open, push};
use super::messages_model::problem;

fn newest(messages: &[MessageView]) -> Option<i64> {
    messages.iter().map(|m| m.seq).max()
}

fn clear_unread(app: &mut LiveApp, id: &ConversationId, seq: Option<i64>) {
    let state = &mut app.members.messages;
    let mut cleared = 0;
    if let Some(c) = state.conversations.iter_mut().find(|c| c.id == *id) {
        cleared = u64::try_from(c.unread).unwrap_or(0);
        c.unread = 0;
        if let Some(seq) = seq.filter(|seq| *seq > c.last_seq) {
            c.last_seq = seq;
        }
    }
    state.unread = state.unread.saturating_sub(cleared);
}

fn merge(into: &mut Vec<MessageView>, messages: Vec<MessageView>) {
    for message in messages {
        match into.iter_mut().find(|m| m.id == message.id) {
            Some(held) => *held = message,
            None => into.push(message),
        }
    }
    into.sort_by_key(|m| m.seq);
}

fn shown(app: &mut LiveApp, id: &ConversationId, messages: Vec<MessageView>, replace: bool) {
    let state = &mut app.members.messages;
    let Some(thread) = state.open.as_mut().filter(|t| t.id == *id) else {
        return;
    };
    let before = newest(&thread.messages);
    if replace {
        thread.messages = messages;
        thread.exhausted = false;
    } else {
        merge(&mut thread.messages, messages);
    }
    thread.problem = None;
    thread.load = if thread.messages.is_empty() {
        PageLoad::Empty
    } else {
        PageLoad::Ready
    };
    let after = newest(&thread.messages);
    clear_unread(app, id, after);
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

fn earlier_shown(app: &mut LiveApp, id: &ConversationId, messages: Vec<MessageView>) {
    let Some(thread) = app.members.messages.open.as_mut().filter(|t| t.id == *id) else {
        return;
    };
    thread.earlier = false;
    if messages.is_empty() {
        thread.exhausted = true;
        return;
    }
    merge(&mut thread.messages, messages);
}

const fn missing(cause: &MembersError) -> Option<ThreadProblem> {
    match cause {
        MembersError::Forbidden | MembersError::NotAMember => Some(ThreadProblem::Forbidden),
        MembersError::Answered { status: 404, .. } => Some(ThreadProblem::NotFound),
        MembersError::Answered { status: 403, .. } => Some(ThreadProblem::Forbidden),
        _ => None,
    }
}

fn read_failed(app: &LiveApp, was: &PageLoad, cause: &MembersError) -> PageLoad {
    tracing::debug!(error = %cause, "a messaging read failed");
    match was {
        PageLoad::Ready | PageLoad::Stale { .. } => was.clone(),
        _ => PageLoad::Failed {
            cause: message_problem_in(app.locale, problem(cause)).to_owned(),
        },
    }
}

fn thread_failed(app: &mut LiveApp, id: &ConversationId, cause: &MembersError) {
    let load = app
        .members
        .messages
        .open
        .as_ref()
        .filter(|t| t.id == *id)
        .map(|t| read_failed(app, &t.load, cause));
    let Some(thread) = app.members.messages.open.as_mut().filter(|t| t.id == *id) else {
        return;
    };
    if let Some(why) = missing(cause) {
        thread.problem = Some(why);
        return;
    }
    if let Some(load) = load {
        thread.load = load;
    }
}

fn step_failed(app: &mut LiveApp, cause: &MembersError) {
    tracing::debug!(error = %cause, "a messaging step failed");
    let state = &mut app.members.messages;
    let held = if let Some(thread) = state.open.as_mut() {
        thread.failed = Some(cause.clone());
        true
    } else if let Some(form) = state.compose.as_mut() {
        form.failed = Some(cause.clone());
        true
    } else {
        false
    };
    if !held {
        let said = message_problem_in(app.locale, problem(cause)).to_owned();
        app.toast_failure(SEND_FAILED, said, None);
    }
}

fn relist(app: &mut LiveApp) {
    push(app, MessagesEffect::List);
}

fn open_id(app: &LiveApp) -> Option<ConversationId> {
    app.members.messages.open.as_ref().map(|t| t.id.clone())
}

fn on_stream(app: &mut LiveApp, frame: StreamFrame) {
    match frame {
        StreamFrame::Ready { unread } => {
            app.members.messages.unread = u64::try_from(unread).unwrap_or(0);
            super::messages::prime(app);
        },
        StreamFrame::Conversation(id) => {
            if open_id(app).as_ref() == Some(&id) {
                push(app, MessagesEffect::Window(id));
            } else {
                relist(app);
            }
        },
        StreamFrame::Resync => {
            relist(app);
            if let Some(id) = open_id(app) {
                push(app, MessagesEffect::Window(id));
            }
        },
    }
}

fn listed(app: &mut LiveApp, mut conversations: Vec<ConversationView>, unread: u64) {
    let state = &mut app.members.messages;
    let mut total = unread;
    if let Some(thread) = state.open.as_ref() {
        let seen = newest(&thread.messages).unwrap_or(0);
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

fn conversation_read(
    app: &mut LiveApp,
    id: &ConversationId,
    result: Result<ConversationView, MembersError>,
) {
    match result {
        Ok(view) => {
            if let Some(thread) = app.members.messages.open.as_mut().filter(|t| t.id == *id) {
                thread.view = Some(view);
            }
        },
        Err(cause) => thread_failed(app, id, &cause),
    }
}

pub fn heard(app: &mut LiveApp, event: MessagesEvent) {
    match event {
        MessagesEvent::Listed(Ok((conversations, unread))) => listed(app, conversations, unread),
        MessagesEvent::Listed(Err(cause)) => {
            let load = read_failed(app, &app.members.messages.load, &cause);
            app.members.messages.load = load;
        },
        MessagesEvent::Directory(Ok(directory)) => {
            let state = &mut app.members.messages;
            state.directory = Some(directory);
            state.people_load = PageLoad::Ready;
            state.directory_error = None;
        },
        MessagesEvent::Directory(Err(cause)) => {
            app.members.messages.directory_error = Some(cause.clone());
            let load = read_failed(app, &app.members.messages.people_load, &cause);
            app.members.messages.people_load = load;
        },
        MessagesEvent::Thread { id, result } => match result {
            Ok(messages) => shown(app, &id, messages, true),
            Err(cause) => thread_failed(app, &id, &cause),
        },
        MessagesEvent::Conversation { id, result } => conversation_read(app, &id, result),
        MessagesEvent::Window { id, result } => match result {
            Ok(messages) => shown(app, &id, messages, false),
            Err(cause) => tracing::debug!(error = %cause, "new messages were not read"),
        },
        MessagesEvent::Earlier { id, result } => match result {
            Ok(messages) => earlier_shown(app, &id, messages),
            Err(cause) => {
                if let Some(thread) = app.members.messages.open.as_mut().filter(|t| t.id == id) {
                    thread.earlier = false;
                }
                step_failed(app, &cause);
            },
        },
        MessagesEvent::Sent { id, result } => sent(app, &id, result),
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
                state.leave_confirm = false;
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
        MessagesEvent::Browsed(result) => browsed(app, result),
        MessagesEvent::Stream(frame) => on_stream(app, frame),
    }
}

fn sent(app: &mut LiveApp, id: &ConversationId, result: Result<MessageView, MembersError>) {
    let state = &mut app.members.messages;
    let Some(thread) = state.open.as_mut().filter(|t| t.id == *id) else {
        return;
    };
    thread.sending = false;
    match result {
        Ok(message) => {
            let shared = message.card.is_some();
            merge(&mut thread.messages, vec![message]);
            thread.load = PageLoad::Ready;
            if !shared {
                state.draft.replace_text(String::new());
                state.attachments.clear();
            }
        },
        Err(cause) => {
            tracing::debug!(error = %cause, "a message was not sent");
            thread.failed = Some(cause);
        },
    }
}

fn browsed(app: &mut LiveApp, result: Result<Vec<ChannelSummary>, MembersError>) {
    let failed = result
        .as_ref()
        .err()
        .zip(app.members.messages.browse.as_ref())
        .map(|(cause, b)| read_failed(app, &b.load, cause));
    let Some(browse) = app.members.messages.browse.as_mut() else {
        return;
    };
    match (result, failed) {
        (Ok(channels), _) => {
            browse.load = if channels.is_empty() {
                PageLoad::Empty
            } else {
                PageLoad::Ready
            };
            browse.channels = channels;
        },
        (Err(_), Some(load)) => browse.load = load,
        (Err(_), None) => {},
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
            tracing::debug!(error = %cause, "a conversation was not created");
            let held = state
                .compose
                .as_mut()
                .filter(|f| f.busy)
                .is_some_and(|form| {
                    form.busy = false;
                    form.failed = Some(cause.clone());
                    true
                });
            if !held {
                let said = message_problem_in(app.locale, problem(&cause)).to_owned();
                app.toast_failure(SEND_FAILED, said, None);
            }
        },
    }
}
