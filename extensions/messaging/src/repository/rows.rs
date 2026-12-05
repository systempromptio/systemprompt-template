//! Decode rows of the messaging queries and their conversion to views.

use chrono::{DateTime, Utc};
use systemprompt::identifiers::{DocumentId, UserId};
use systemprompt_messaging_wire::{
    Access, ConversationClass, ConversationKind, Member, MemberId, MemberKind,
};

use crate::ids::{ChatMessageId, ConversationId};
use crate::models::{ConversationView, MessageView};
use crate::rules::{
    author_kind_of, card_of, conversation_class, effective_visibility, may_refill, member_kind_of,
    visibility_of,
};

#[derive(Debug)]
pub(crate) struct ConversationRow {
    pub id: ConversationId,
    pub kind: String,
    pub name: Option<String>,
    pub visibility: String,
    pub turn_budget: i32,
    pub members: Vec<String>,
    pub member_kinds: Vec<String>,
    pub member_reads: Vec<i64>,
    pub last_seq: i64,
    pub last_read_seq: i64,
    pub unread: i64,
    pub is_member: bool,
    pub agent_only: bool,
    pub steers: bool,
    pub created_at: DateTime<Utc>,
}

impl From<ConversationRow> for ConversationView {
    fn from(row: ConversationRow) -> Self {
        let kind = ConversationKind::from_stored(&row.kind);
        let is_member = row.is_member;
        let members: Vec<Member> = row
            .members
            .into_iter()
            .zip(
                row.member_kinds
                    .iter()
                    .map(String::as_str)
                    .chain(std::iter::repeat("user")),
            )
            .zip(
                row.member_reads
                    .iter()
                    .copied()
                    .map(Some)
                    .chain(std::iter::repeat(None)),
            )
            .map(|((id, stored), read)| {
                let kind = member_kind_of(stored);
                Member {
                    id: MemberId::new(id),
                    kind,
                    last_read_seq: read.filter(|_| is_member && kind == MemberKind::User),
                }
            })
            .collect();
        let kinds: Vec<MemberKind> = members.iter().map(|member| member.kind).collect();
        let class = conversation_class(kind, row.agent_only, &kinds);
        let has_agent = kinds.contains(&MemberKind::Agent);
        Self {
            id: row.id,
            kind,
            class,
            visibility: effective_visibility(row.agent_only, visibility_of(&row.visibility)),
            name: row.name,
            members,
            last_seq: row.last_seq,
            last_read_seq: row.last_read_seq,
            unread: row.unread,
            turn_budget: (class == ConversationClass::AgentOnly).then_some(row.turn_budget),
            created_at: row.created_at,
            access: if row.is_member {
                Access::Member
            } else {
                Access::Reader
            },
            can_refill: may_refill(row.is_member, row.steers, has_agent),
        }
    }
}

#[derive(Debug)]
pub(crate) struct ConversationHeadRow {
    pub kind: String,
    pub created_by: UserId,
    pub turn_owner: Option<UserId>,
}

#[derive(Debug)]
pub(crate) struct AccessRow {
    pub kind: String,
    pub visibility: String,
    pub is_member: bool,
    pub agent_only: bool,
}

#[derive(Debug)]
pub(crate) struct MemberRow {
    pub id: String,
    pub kind: String,
}

impl MemberRow {
    pub(crate) fn kind(&self) -> MemberKind {
        member_kind_of(&self.kind)
    }
}

#[derive(Debug)]
pub(crate) struct NewestRow {
    pub conversation_id: ConversationId,
    pub seq: i64,
    pub author_id: String,
    pub body: String,
    pub created_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug)]
pub(crate) struct PendingGrantRow {
    pub document_id: DocumentId,
    pub member_id: UserId,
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
    pub author_id: String,
    pub author_kind: String,
    pub body: String,
    pub attachments: Vec<String>,
    pub card_kind: Option<String>,
    pub card_id: Option<String>,
    pub card_title: Option<String>,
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
            author_id: MemberId::new(row.author_id),
            author_kind: author_kind_of(&row.author_kind),
            body: row.body,
            attachments: row.attachments.into_iter().map(DocumentId::new).collect(),
            card: card_of(row.card_kind.as_deref(), row.card_id, row.card_title),
            created_at: row.created_at,
            edited_at: row.edited_at,
            deleted_at: row.deleted_at,
        }
    }
}
