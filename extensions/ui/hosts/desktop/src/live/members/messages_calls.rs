//! What the Messages destination asks the messaging member for, and what
//! comes back: each call and its answer, the stream's frames among them.

use systemprompt_identifiers::DocumentId;
use systemprompt_messaging_wire::{
    Card, ChannelSummary, ConversationId, ConversationView, CreateConversation, Directory,
    MemberId, MemberRef, MessageView, StreamFrame,
};

use super::error::MembersError;

#[derive(Debug, Clone)]
pub enum MessagesEffect {
    List,
    Directory,
    Thread(ConversationId),
    Conversation(ConversationId),
    Window(ConversationId),
    Earlier {
        id: ConversationId,
        before: i64,
    },
    Send {
        id: ConversationId,
        body: String,
        attachments: Vec<DocumentId>,
        card: Option<Card>,
    },
    MarkRead {
        id: ConversationId,
        seq: i64,
    },
    Create(CreateConversation),
    Join(ConversationId),
    Leave {
        id: ConversationId,
        user: MemberId,
    },
    AddMember {
        id: ConversationId,
        member: MemberRef,
    },
    Browse,
    Refill(ConversationId),
}

#[derive(Debug, Clone)]
pub enum MessagesEvent {
    Listed(Result<(Vec<ConversationView>, u64), MembersError>),
    Directory(Result<Directory, MembersError>),
    Thread {
        id: ConversationId,
        result: Result<Vec<MessageView>, MembersError>,
    },
    Conversation {
        id: ConversationId,
        result: Result<ConversationView, MembersError>,
    },
    Window {
        id: ConversationId,
        result: Result<Vec<MessageView>, MembersError>,
    },
    Earlier {
        id: ConversationId,
        result: Result<Vec<MessageView>, MembersError>,
    },
    Sent {
        id: ConversationId,
        result: Result<MessageView, MembersError>,
    },
    Marked(Result<(), MembersError>),
    Created(Result<ConversationView, MembersError>),
    Joined {
        id: ConversationId,
        result: Result<(), MembersError>,
    },
    Left {
        id: ConversationId,
        result: Result<(), MembersError>,
    },
    MemberAdded {
        id: ConversationId,
        result: Result<(), MembersError>,
    },
    Browsed(Result<Vec<ChannelSummary>, MembersError>),
    Refilled {
        id: ConversationId,
        result: Result<(), MembersError>,
    },
    Stream(StreamFrame),
}
