//! Typed identifiers of the messaging tables.
//!
//! Declared in `systemprompt-messaging-wire`, so the server and the desktop
//! client share one type per id; the `sqlx` feature keeps the column shape a
//! bare string that `query_as!` binds and decodes with
//! `AS "col!: ConversationId"`.

pub use systemprompt_messaging_wire::{ChatMessageId, ConversationId};
