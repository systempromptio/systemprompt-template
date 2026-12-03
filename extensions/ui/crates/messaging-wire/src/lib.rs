//! The client-side contract of the messaging extension.
//!
//! The conversations, messages, members, directory and stream frames of team
//! messaging as the `/api/messaging` routes and the desktop client exchange
//! them, the identifiers they carry and the route paths. The server derives
//! `JsonSchema` with the `schema` feature, binds the identifiers in queries
//! with `sqlx` and mints them with `generate`; a client needs none of them.
//! Nothing here reaches a database or the network.

pub mod conversation;
pub mod directory;
pub mod ids;
pub mod member;
pub mod message;
pub mod paths;
pub mod requests;
pub mod stream;
pub mod system;

pub use conversation::{
    Access, ChannelList, ChannelSummary, ConversationClass, ConversationKind, ConversationList,
    ConversationView, Visibility,
};
pub use directory::{AgentEntry, Directory, Person};
pub use ids::{ChatMessageId, ConversationId, MemberId};
pub use member::{Member, MemberKind, MemberRef};
pub use message::{AuthorKind, Card, CardKind, MessagePage, MessageView};
pub use requests::{
    AddMember, CreateConversation, EditMessage, HistoryQuery, MarkRead, PostMessage, ReadState,
    RefillTurns, UnreadCounts, UnreadEntry,
};
pub use stream::{StreamFrame, UnknownFrame};
