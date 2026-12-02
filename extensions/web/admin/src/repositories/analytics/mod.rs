//! Persistence for the analytics pages and their CSV exports.

#[cfg(feature = "mcp")]
pub mod artifacts;
#[cfg(feature = "content")]
pub mod content_rollup;
#[cfg(feature = "agents")]
pub mod context_detail;
#[cfg(feature = "agents")]
mod context_messages;
#[cfg(feature = "mcp")]
pub mod context_tool_calls;
#[cfg(feature = "agents")]
pub mod conversation_rows;
#[cfg(feature = "agents")]
pub mod conversations;
pub mod dashboard_report;
#[cfg(feature = "gateway")]
pub mod request_stats;
#[cfg(feature = "gateway")]
pub mod requests;
#[cfg(feature = "agents")]
pub mod session_detail;
pub mod session_quality;
#[cfg(feature = "gateway")]
pub mod site;
pub mod tools;


#[cfg(feature = "gateway")]
pub(crate) fn request_filter(
    range: crate::util::time_range::TimeRange,
    scope: &crate::repositories::scope::SubjectScope,
) -> systemprompt::ai::repository::AiRequestFilter {
    systemprompt::ai::repository::AiRequestFilter {
        since: Some(range.from),
        until: Some(range.to),
        user_ids: scope.user_ids(),
        ..Default::default()
    }
}

// Why: every group of a window; core caps an aggregate at its limit.
#[cfg(any(feature = "gateway", feature = "agents"))]
pub(crate) const ALL_GROUPS: i64 = 100_000;
#[cfg(feature = "agents")]
pub use conversations::{
    ConversationDetail, ConversationListFilter, ConversationListItem, HistoryScope, RawTurnBody,
    TranscriptTurn, history_scope_for,
};
pub use tools::ToolRow;
