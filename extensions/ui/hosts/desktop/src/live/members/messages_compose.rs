//! The Messages presses beyond reading and sending.
//!
//! The new-group form (name checked as the server checks it, an agent-only
//! conversation inviting agents only), the public groups to browse and join,
//! leaving and adding to the open conversation, refilling an agent-only
//! conversation's turns, a card opening its session, document or approval, and
//! a session, document or approval shared into a conversation as a card.

use systemprompt_engine::store::SessionId;
use systemprompt_identifiers::DocumentId;
use systemprompt_messaging_wire::{
    Access, Card, CardKind, ConversationId, ConversationKind, ConversationView, CreateConversation,
    MemberId, MemberRef, Visibility,
};
use systemprompt_ui_views::business::GroupProblem;
use systemprompt_ui_views::components::reference::Reference;
use systemprompt_ui_views::frame::work::{DestinationView, WorkIntent, WorkSubject};
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::transcript::RowRef;

use super::super::{LiveApp, work};
use super::error::MembersError;
use super::messages::{
    BrowseState, ComposeState, MessagesEffect, open_conversation, push, read_directory, start_dm,
};
use super::messages_names::{directory_people, member_of};

const NAME_MAX: usize = 40;

#[must_use]
pub fn checked_name(name: &str) -> Option<String> {
    let name = name.trim().trim_start_matches('#').to_ascii_lowercase();
    let valid = (1..=NAME_MAX).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_');
    valid.then_some(name)
}

pub fn begin(app: &mut LiveApp) {
    let state = &mut app.members.messages;
    state.browse = None;
    state.group_name.replace_text(String::new());
    state.opening.replace_text(String::new());
    state.compose = Some(ComposeState::default());
    if state.directory.is_none() {
        read_directory(app);
    }
}

pub const fn set_public(app: &mut LiveApp, public: bool) {
    if let Some(form) = app.members.messages.compose.as_mut()
        && !form.agent_only
    {
        form.public = public;
    }
}

pub fn set_agent_only(app: &mut LiveApp, on: bool) {
    if let Some(form) = app.members.messages.compose.as_mut() {
        form.agent_only = on;
        if on {
            form.invitees.retain(|m| matches!(m, MemberRef::Agent(_)));
        }
    }
}

pub fn toggle(app: &mut LiveApp, row: &RowRef) {
    let Some(member) = member_of(row) else {
        return;
    };
    let Some(form) = app.members.messages.compose.as_mut() else {
        return;
    };
    if form.agent_only && matches!(member, MemberRef::User(_)) {
        return;
    }
    if let Some(at) = form.invitees.iter().position(|m| *m == member) {
        form.invitees.remove(at);
    } else {
        form.invitees.push(member);
    }
}

pub fn create(app: &mut LiveApp) {
    let state = &mut app.members.messages;
    let typed = state.group_name.text.clone();
    let opening = state.opening.text.trim().to_owned();
    let Some(form) = state.compose.as_mut() else {
        return;
    };
    if form.busy {
        return;
    }
    let Some(name) = checked_name(&typed) else {
        form.problem = Some(GroupProblem::BadName);
        return;
    };
    if form.agent_only
        && !form
            .invitees
            .iter()
            .any(|m| matches!(m, MemberRef::Agent(_)))
    {
        form.problem = Some(GroupProblem::NeedsAgent);
        return;
    }
    form.busy = true;
    form.problem = None;
    form.failed = None;
    let visibility = if form.public || form.agent_only {
        Visibility::Public
    } else {
        Visibility::Private
    };
    let create = CreateConversation::Channel {
        name,
        visibility,
        members: form.invitees.clone(),
        opening: (form.agent_only && !opening.is_empty()).then_some(opening),
        agent_only: form.agent_only,
    };
    push(app, MessagesEffect::Create(create));
}

pub fn browse(app: &mut LiveApp) {
    let state = &mut app.members.messages;
    state.compose = None;
    let channels = state.browse.take().map(|b| b.channels).unwrap_or_default();
    state.browse = Some(BrowseState {
        load: if channels.is_empty() {
            PageLoad::Loading
        } else {
            PageLoad::Ready
        },
        channels,
    });
    push(app, MessagesEffect::Browse);
}

pub fn join(app: &mut LiveApp, id: ConversationId) {
    if let Some(thread) = app.members.messages.open.as_mut().filter(|t| t.id == id) {
        thread.failed = None;
    }
    push(app, MessagesEffect::Join(id));
}

fn open_id(app: &LiveApp) -> Option<ConversationId> {
    app.members.messages.open.as_ref().map(|t| t.id.clone())
}

fn shown(app: &LiveApp) -> Option<&ConversationView> {
    let state = &app.members.messages;
    let thread = state.open.as_ref()?;
    state
        .conversations
        .iter()
        .find(|c| c.id == thread.id)
        .or(thread.view.as_ref())
}

fn asks_first(app: &LiveApp) -> bool {
    shown(app).is_some_and(|c| {
        c.kind == ConversationKind::Channel
            && c.visibility == Visibility::Private
            && c.access == Access::Member
    })
}

pub fn leave(app: &mut LiveApp) {
    let Some(id) = open_id(app) else {
        return;
    };
    if asks_first(app) && !app.members.messages.leave_confirm {
        app.members.messages.leave_confirm = true;
        return;
    }
    app.members.messages.leave_confirm = false;
    let me = app
        .members
        .messages
        .directory
        .as_ref()
        .map(|d| MemberId::new(d.me.id.as_str()));
    let Some(user) = me else {
        if let Some(thread) = app.members.messages.open.as_mut() {
            thread.failed = Some(MembersError::NoIdentity);
        }
        read_directory(app);
        return;
    };
    push(app, MessagesEffect::Leave { id, user });
}

pub fn add_member(app: &mut LiveApp, row: &RowRef) {
    let (Some(id), Some(member)) = (open_id(app), member_of(row)) else {
        return;
    };
    push(app, MessagesEffect::AddMember { id, member });
}

pub fn refill(app: &mut LiveApp) {
    if !shown(app).is_some_and(|c| c.can_refill) {
        return;
    }
    if let Some(id) = open_id(app) {
        push(app, MessagesEffect::Refill(id));
    }
}

pub fn open_card(app: &mut LiveApp, row: &RowRef) {
    let card = app.members.messages.open.as_ref().and_then(|t| {
        t.messages
            .iter()
            .rev()
            .filter_map(|m| m.card.as_ref())
            .find(|c| c.id == row.0)
            .cloned()
    });
    let Some(card) = card else {
        return;
    };
    let subject = match card.kind {
        CardKind::Session => {
            if let Ok(id) = SessionId::parse(&card.id)
                && app.sessions.contains(&id)
            {
                app.select(id);
            }
            return;
        },
        CardKind::Document => {
            if DocumentId::try_new(card.id.clone()).is_err() {
                return;
            }
            WorkSubject::Document {
                id: card.id,
                title: card.title,
            }
        },
        CardKind::Approval => WorkSubject::Decision {
            id: card.id,
            title: card.title,
        },
    };
    work::work(app, WorkIntent::Open(subject));
}

pub fn share(app: &mut LiveApp, id: ConversationId, card: Card) {
    open_conversation(app, id.clone());
    push(
        app,
        MessagesEffect::Send {
            id,
            body: String::new(),
            attachments: Vec::new(),
            card: Some(card),
        },
    );
}

fn person_named(app: &LiveApp, name: &str) -> Option<MemberRef> {
    let wanted = name.to_lowercase();
    let directory = app.members.messages.directory.as_ref()?;
    directory_people(directory)
        .into_iter()
        .find(|p| p.handle.to_lowercase() == wanted || p.name.to_lowercase() == wanted)
        .map(|p| p.member)
}

pub fn open_reference(app: &mut LiveApp, reference: &Reference) {
    match reference {
        Reference::Group(name) => {
            let name = name.trim_start_matches('#');
            let found = app
                .members
                .messages
                .conversations
                .iter()
                .find(|c| c.name.as_deref() == Some(name))
                .map(|c| c.id.clone());
            match found {
                Some(id) => open_conversation(app, id),
                None => work::open_destination(app, DestinationView::Messages),
            }
        },
        Reference::Person(name) => match person_named(app, name.trim_start_matches('@')) {
            Some(member) => start_dm(app, member),
            None => work::open_destination(app, DestinationView::Messages),
        },
    }
}
