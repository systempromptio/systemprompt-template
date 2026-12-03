//! The stop line a post addressed to an agent gets when agent replies are
//! compiled out, posted once per run of unanswered posts rather than per post.

use systemprompt_messaging_wire::AuthorKind;
use systemprompt_messaging_wire::system::AGENT_UNAVAILABLE;

use super::MessagingService;
use crate::ids::ConversationId;
use crate::rules::{agent_unavailable_already, author_kind_of};

impl MessagingService {
    pub(super) async fn note_agent_unavailable(&self, conversation: &ConversationId, posted: i64) {
        let earlier = match self
            .messages
            .list_page(conversation, Some(posted), None, 20)
            .await
        {
            Ok(rows) => rows,
            Err(error) => {
                tracing::warn!(conversation = %conversation.as_str(), %error, "agent_unavailable check failed");
                return;
            },
        };
        let newest_first: Vec<(AuthorKind, &str)> = earlier
            .iter()
            .rev()
            .map(|row| (author_kind_of(&row.author_kind), row.body.as_str()))
            .collect();
        if agent_unavailable_already(&newest_first, AGENT_UNAVAILABLE) {
            return;
        }
        if let Err(error) = self.post_system(conversation, AGENT_UNAVAILABLE).await {
            tracing::warn!(conversation = %conversation.as_str(), %error, "agent_unavailable could not be posted");
        }
    }
}
