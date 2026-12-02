//! The mention field's words in English.

use super::MentionWords;

#[must_use]
pub(super) const fn text(key: MentionWords) -> &'static str {
    match key {
        MentionWords::Agent => "Agent",
        MentionWords::AgentHint => "Your agent, in the chat that uses this document",
        MentionWords::List => "Mention someone",
        MentionWords::ReadOnly => "You can read this document and its comments, not write them.",
    }
}
