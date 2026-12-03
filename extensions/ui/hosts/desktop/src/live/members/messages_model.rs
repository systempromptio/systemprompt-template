//! The Messages state as the views draw it.

use chrono::{DateTime, Local, Utc};
use systemprompt_ui_views::business::{
    AttachmentChip, AuthorKind, ConversationMode, ConversationRow, MessageLine, MessagesModel,
    ThreadView,
};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::transcript::RowRef;

use super::ids::MemberUserId;
use super::messages::MessagesState;
use super::wire_messages::{self, ConversationView, MessageView};
use super::wire_people::Person;

const fn mode(wire: wire_messages::Mode) -> ConversationMode {
    match wire {
        wire_messages::Mode::H2h => ConversationMode::H2h,
        wire_messages::Mode::A2h => ConversationMode::A2h,
        wire_messages::Mode::A2a => ConversationMode::A2a,
    }
}

// Why: a member by the name the directory gives them, else by the id the
// instance names them with.
fn named(people: &[Person], id: &MemberUserId) -> String {
    people
        .iter()
        .find(|p| p.id == *id)
        .map_or_else(|| id.to_string(), Person::name)
}

fn when(at: DateTime<Utc>) -> String {
    at.with_timezone(&Local)
        .format("%Y-%m-%d %H:%M")
        .to_string()
}

// Why: a channel by its name; a direct message by who is in it, as the
// instance names them.
fn title(c: &ConversationView, people: &[Person]) -> String {
    c.name.clone().map_or_else(
        || {
            c.members
                .iter()
                .map(|id| named(people, id))
                .collect::<Vec<_>>()
                .join(", ")
        },
        |name| format!("#{name}"),
    )
}

fn line(m: &MessageView, people: &[Person]) -> MessageLine {
    let agent = matches!(m.author_kind, wire_messages::AuthorKind::Agent);
    MessageLine {
        id: RowRef(m.id.to_string()),
        author: named(people, &m.author_id),
        author_kind: if agent {
            AuthorKind::Agent
        } else {
            AuthorKind::Person
        },
        agent: m.agent_label.clone().filter(|_| agent),
        mine: false,
        body: m.body.clone(),
        when: when(m.created_at),
        edited: m.edited_at.is_some(),
        deleted: m.deleted_at.is_some(),
        attachments: m.attachments.iter().map(ToString::to_string).collect(),
    }
}

impl MessagesState {
    #[must_use]
    pub fn model(&self, locale: Locale, can_attach: bool, people: &[Person]) -> MessagesModel {
        let thread = self.open.as_ref().map(|t| ThreadView {
            title: self
                .conversations
                .iter()
                .find(|c| c.id == t.id)
                .map_or_else(|| t.id.to_string(), |c| title(c, people)),
            mode: self
                .conversations
                .iter()
                .find(|c| c.id == t.id)
                .map_or(ConversationMode::H2h, |c| mode(c.mode)),
            earlier_shown: self.earlier_shown,
            load: t.load.clone(),
            messages: t.messages.iter().map(|m| line(m, people)).collect(),
            attachments: self
                .attachments
                .iter()
                .map(|(id, name)| AttachmentChip {
                    id: RowRef(id.to_string()),
                    name: name.clone(),
                })
                .collect(),
            sending: t.sending,
            can_attach,
            failed: t.failed.clone(),
        });
        MessagesModel {
            place: systemprompt_ui_views::frame::work::Place::Pane,
            locale,
            load: self.load.clone(),
            unread: u32::try_from(self.unread).unwrap_or(u32::MAX),
            conversations: self
                .conversations
                .iter()
                .map(|c| ConversationRow {
                    id: RowRef(c.id.to_string()),
                    title: title(c, people),
                    mode: mode(c.mode),
                    unread: u32::try_from(c.unread).unwrap_or(0),
                    selected: self.open.as_ref().is_some_and(|t| t.id == c.id),
                })
                .collect(),
            thread,
        }
    }
}
