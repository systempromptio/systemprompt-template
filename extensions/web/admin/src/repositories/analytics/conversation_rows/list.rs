//! Compatibility entry point; rows and their count come from one snapshot.
use super::{ConversationFilter, ConversationPage, ConversationPageMode, ConversationRow};
use crate::repositories::{AnalyticsRepository, RepoError};

impl AnalyticsRepository {
    pub async fn list_conversations_paged(
        &self,
        filter: &ConversationFilter,
        page: ConversationPage,
    ) -> Result<(Vec<ConversationRow>, i64), RepoError> {
        let result = self
            .load_conversation_page(filter, page, ConversationPageMode::All)
            .await?;
        Ok((result.conversations, result.totals.conversations))
    }
}
