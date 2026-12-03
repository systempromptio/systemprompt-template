//! Decode rows of the messaging queries and their conversion to views.

use chrono::{DateTime, Utc};
use systemprompt::identifiers::{DocumentId, UserId};

use crate::authorship::{AuthorKind, ConversationMode};
use crate::ids::{ChatMessageId, ConversationId};
use crate::models::{ConversationView, MessageView};

#[derive(Debug)]
pub(crate) struct ConversationRow {
    pub id: ConversationId,
    pub kind: String,
    pub name: Option<String>,
    pub members: Vec<String>,
    pub last_seq: i64,
    pub last_read_seq: i64,
    pub unread: i64,
    pub created_at: DateTime<Utc>,
}

impl From<ConversationRow> for ConversationView {
    fn from(row: ConversationRow) -> Self {
        Self {
            id: row.id,
            kind: row.kind,
            name: row.name,
            members: row.members.into_iter().map(UserId::new).collect(),
            last_seq: row.last_seq,
            last_read_seq: row.last_read_seq,
            unread: row.unread,
            created_at: row.created_at,
            mode: ConversationMode::default(),
        }
    }
}

#[derive(Debug)]
pub(crate) struct UnreadRow {
    pub conversation_id: ConversationId,
    pub unread: i64,
}

#[derive(Debug)]
pub(crate) struct MessageRow {
    pub id: ChatMessageId,
    pub conversation_id: ConversationId,
    pub seq: i64,
    pub author_id: UserId,
    pub author_kind: String,
    pub agent_label: Option<String>,
    pub body: String,
    pub attachments: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub edited_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl From<MessageRow> for MessageView {
    fn from(row: MessageRow) -> Self {
        Self {
            id: row.id,
            conversation_id: row.conversation_id,
            seq: row.seq,
            author_id: row.author_id,
            author_kind: AuthorKind::from_column(&row.author_kind),
            agent_label: row.agent_label,
            body: row.body,
            attachments: row.attachments.into_iter().map(DocumentId::new).collect(),
            created_at: row.created_at,
            edited_at: row.edited_at,
            deleted_at: row.deleted_at,
        }
    }
}
