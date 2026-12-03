//! The messaging route paths.
//!
//! Every route is relative to [`BASE`], with `{name}` path parameters, so the
//! server mounts and the client fills the same strings.

pub const BASE: &str = "/api/messaging";

pub const CONVERSATIONS: &str = "/conversations";
pub const CONVERSATION: &str = "/conversations/{id}";
pub const MEMBERS: &str = "/conversations/{id}/members";
pub const MEMBER: &str = "/conversations/{id}/members/{user_id}";
pub const MESSAGES: &str = "/conversations/{id}/messages";
pub const MESSAGE: &str = "/conversations/{id}/messages/{message_id}";
pub const READ: &str = "/conversations/{id}/read";
pub const JOIN: &str = "/conversations/{id}/join";
pub const TURNS: &str = "/conversations/{id}/turns";
pub const UNREAD: &str = "/unread";
pub const STREAM: &str = "/stream";
pub const DIRECTORY: &str = "/directory";
pub const CHANNELS: &str = "/channels";

pub const ID: &str = "id";
pub const USER_ID: &str = "user_id";
pub const MESSAGE_ID: &str = "message_id";
pub const BEFORE_SEQ: &str = "before_seq";
pub const AFTER_SEQ: &str = "after_seq";
pub const LIMIT: &str = "limit";
