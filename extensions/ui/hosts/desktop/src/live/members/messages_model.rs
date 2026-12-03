//! The Messages state as the views draw it.

use chrono::{DateTime, Local, Utc};
use systemprompt_ui_views::business::{
    AttachmentChip, ConversationRow, MessageLine, MessagesModel, ThreadView,
};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::transcript::RowRef;

use super::messages::MessagesState;
use super::wire_messages::{ConversationView, MessageView};

fn when(at: DateTime<Utc>) -> String {
    at.with_timezone(&Local)
        .format("%Y-%m-%d %H:%M")
        .to_string()
}

// Why: a channel by its name; a direct message by who is in it, as the
// instance names them.
fn title(c: &ConversationView) -> String {
    c.name.clone().map_or_else(
        || {
            c.members
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        },
        |name| format!("#{name}"),
    )
}

fn line(m: &MessageView) -> MessageLine {
    MessageLine {
        id: RowRef(m.id.to_string()),
        author: m.author_id.to_string(),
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
    pub fn model(&self, locale: Locale, can_attach: bool) -> MessagesModel {
        let thread = self.open.as_ref().map(|t| ThreadView {
            title: self
                .conversations
                .iter()
                .find(|c| c.id == t.id)
                .map_or_else(|| t.id.to_string(), title),
            load: t.load.clone(),
            messages: t.messages.iter().map(line).collect(),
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
                    title: title(c),
                    unread: u32::try_from(c.unread).unwrap_or(0),
                    selected: self.open.as_ref().is_some_and(|t| t.id == c.id),
                })
                .collect(),
            thread,
        }
    }
}
