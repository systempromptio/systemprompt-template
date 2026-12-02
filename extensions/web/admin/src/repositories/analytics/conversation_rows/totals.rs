//! The KPI strip above a conversation list, computed over the same filter the
//! list pages through; optionally over the preceding window of equal length
//! so each figure can carry a delta.


use super::ConversationFilter;
use systemprompt::ai::repository::{AiRequestDimension, AiRequestFilter};

use crate::repositories::{AnalyticsRepository, RepoError};

#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct ConversationTotals {
    pub conversations: i64,
    pub users: i64,
    pub turns: i64,
    pub side_calls: i64,
    pub tool_calls: i64,
    pub error_conversations: i64,
    pub total_tokens: i64,
    pub total_cost_microdollars: i64,
    pub side_call_cost_microdollars: i64,
}

impl AnalyticsRepository {
    pub async fn get_conversation_totals(
        &self,
        filter: &ConversationFilter,
    ) -> Result<ConversationTotals, sqlx::Error> {
        Ok(self
            .load_conversation_page(
                filter,
                super::ConversationPage::default(),
                super::ConversationPageMode::Totals,
            )
            .await?
            .totals)
    }

    pub async fn list_distinct_models(&self) -> Result<Vec<String>, RepoError> {
        let mut models: Vec<String> = self
            .core
            .requests
            .aggregate(
                &AiRequestFilter::default(),
                Some(AiRequestDimension::Model),
                None,
                100_000,
            )
            .await?
            .into_iter()
            .map(|g| g.key)
            .filter(|m| m != "unrouted")
            .collect();
        models.sort();
        Ok(models)
    }
}
