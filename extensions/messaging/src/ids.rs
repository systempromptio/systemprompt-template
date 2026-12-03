//! Typed identifiers of the messaging tables.
//!
//! Declared locally, as the web extension does, so the wire and column shape
//! stay a bare string and `query_as!` binds and decodes them with
//! `AS "col!: ConversationId"`.

use systemprompt_member_kit::member_id;

member_id!(ConversationId, generate);
member_id!(ChatMessageId, generate);
