//! One user's latest conversations — the profile pane's recent list and the
//! roster's "what were they last doing" link. Side-call-only conversations are
//! never listed here: a probe is not something a person talked about.

use systemprompt::identifiers::UserId;

use super::ConversationRow;
use crate::repositories::{AnalyticsRepository, RepoError};

impl AnalyticsRepository {
    pub async fn find_latest_conversation(
        &self,
        user_id: &UserId,
    ) -> Result<Option<ConversationRow>, RepoError> {
        Ok(self.list_recent_conversations(user_id, 1).await?.pop())
    }

    pub async fn list_recent_conversations(
        &self,
        user_id: &UserId,
        limit: i64,
    ) -> Result<Vec<ConversationRow>, RepoError> {
        let filter = super::ConversationFilter {
            user_id: Some(user_id.clone()),
            ..super::ConversationFilter::default()
        };
        let page = super::ConversationPage {
            limit,
            ..super::ConversationPage::default()
        };
        Ok(self.list_conversations_paged(&filter, page).await?.0)
    }
}
