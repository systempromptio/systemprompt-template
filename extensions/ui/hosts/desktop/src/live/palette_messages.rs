//! The Messages entries of the command palette: one per conversation
//! (opening its thread), one per person or agent in the directory (starting a
//! direct message) and, while a session, a document or an approval is in
//! front, one "Share to" entry per conversation this account posts to.

use systemprompt_messaging_wire::{
    Access, Card, CardKind, ConversationId, ConversationView, MemberRef,
};
use systemprompt_ui_views::business::share_to_in;
use systemprompt_ui_views::components::palette::PaletteEntry;
use systemprompt_ui_views::frame::work::{DestinationView, WorkSubject};
use systemprompt_ui_views::pickers::session_items;

use super::members::{messages, messages_compose};
use super::{LiveApp, work};

const CONVERSATION: &str = "Conversation:";
const PERSON: &str = "Person:";
const SHARE: &str = "Share:";
const CARD_TITLE_MAX: usize = 200;

fn member_key(member: &MemberRef) -> String {
    match member {
        MemberRef::User(id) => format!("user:{}", id.as_str()),
        MemberRef::Agent(name) => format!("agent:{name}"),
    }
}

fn conversation_title(c: &ConversationView, people: &[(MemberRef, String)]) -> String {
    if let Some(name) = &c.name {
        return format!("#{name}");
    }
    let named: Vec<&str> = c
        .members
        .iter()
        .filter_map(|m| {
            people
                .iter()
                .find(|(member, _)| match member {
                    MemberRef::User(id) => id.as_str() == m.id.as_str(),
                    MemberRef::Agent(name) => name == m.id.as_str(),
                })
                .map(|(_, name)| name.as_str())
        })
        .collect();
    if named.is_empty() {
        c.members
            .iter()
            .map(|m| m.id.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    } else {
        named.join(", ")
    }
}

pub(super) fn messages_entries(app: &LiveApp) -> Vec<PaletteEntry> {
    if super::destinations::refusal(app, DestinationView::Messages).is_some() {
        return Vec::new();
    }
    let group = DestinationView::Messages.name_in(app.locale);
    let people = messages::people(app);
    let conversations = app.members.messages.conversations.iter().map(|c| {
        PaletteEntry::new(
            format!("{CONVERSATION}{}", c.id),
            conversation_title(c, &people),
            group,
        )
    });
    let direct = people.iter().map(|(member, name)| {
        PaletteEntry::new(
            format!("{PERSON}{}", member_key(member)),
            name.clone(),
            group,
        )
    });
    let share = shareable(app).map(|_| {
        app.members
            .messages
            .conversations
            .iter()
            .filter(|c| c.access == Access::Member)
            .map(|c| {
                let title = conversation_title(c, &people);
                PaletteEntry::new(
                    format!("{SHARE}{}", c.id),
                    share_to_in(app.locale, &title),
                    group,
                )
            })
            .collect::<Vec<_>>()
    });
    conversations
        .chain(direct)
        .chain(share.into_iter().flatten())
        .collect()
}

fn card(kind: CardKind, id: &str, title: &str) -> Option<Card> {
    let title: String = title.trim().chars().take(CARD_TITLE_MAX).collect();
    (!id.is_empty() && !title.is_empty()).then(|| Card {
        kind,
        id: id.to_owned(),
        title,
    })
}

// Why: what is in front of the user to share, the most specific first: the
// document in the centre, then the approval or document in the open pane,
// then the session the window shows.
fn shareable(app: &LiveApp) -> Option<Card> {
    if let Some(open) = work::centre::document(app) {
        return card(CardKind::Document, open.id.as_str(), &open.name);
    }
    let pane = app
        .work
        .side
        .open
        .then(|| app.work.pane.current())
        .flatten();
    match pane {
        Some(WorkSubject::Decision { id, title }) => return card(CardKind::Approval, id, title),
        Some(WorkSubject::Document { id, title } | WorkSubject::DocumentSide { id, title }) => {
            return card(CardKind::Document, id, title);
        },
        _ => {},
    }
    let session = app.current()?.as_str().to_owned();
    let title = session_items(&app.sidebar_rows())
        .into_iter()
        .find(|item| item.id.0 == session)
        .map(|item| item.label)?;
    card(CardKind::Session, &session, &title)
}

fn share(app: &mut LiveApp, conversation: &str) {
    if let Some(card) = shareable(app) {
        messages_compose::share(app, ConversationId::new(conversation), card);
    }
}

fn start_dm(app: &mut LiveApp, key: &str) {
    let found = messages::people(app)
        .into_iter()
        .map(|(member, _)| member)
        .find(|member| member_key(member) == key);
    if let Some(member) = found {
        messages::start_dm(app, member);
    }
}

// Why: the chosen entry when it is one of Messages', run as its own control
// runs it; false when the id is not one of these.
pub(super) fn run(app: &mut LiveApp, id: &str) -> bool {
    if let Some(conversation) = id.strip_prefix(CONVERSATION) {
        messages::open_conversation(app, ConversationId::new(conversation));
    } else if let Some(person) = id.strip_prefix(PERSON) {
        start_dm(app, person);
    } else if let Some(conversation) = id.strip_prefix(SHARE) {
        share(app, conversation);
    } else {
        return false;
    }
    true
}
