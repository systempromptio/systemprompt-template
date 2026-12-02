//! Model-usage distribution feeding the pie chart.

use systemprompt::ai::repository::AiRequestDimension;

use crate::util::time_range::TimeRange;

use super::SiteScope;
use crate::repositories::analytics::ALL_GROUPS;
use crate::repositories::{AnalyticsRepository, RepoError};

#[derive(Debug, Clone)]
pub struct ModelDistributionRow {
    pub model: String,
    pub requests: i64,
    pub tokens: i64,
    pub cost_microdollars: i64,
}

impl AnalyticsRepository {
    pub async fn list_model_distribution(
        &self,
        range: TimeRange,
        scope: &SiteScope,
    ) -> Result<Vec<ModelDistributionRow>, RepoError> {
        let mut rows: Vec<ModelDistributionRow> = self
            .core
            .requests
            .aggregate(
                &scope.request_filter(range),
                Some(AiRequestDimension::Model),
                None,
                ALL_GROUPS,
            )
            .await?
            .into_iter()
            .map(|g| ModelDistributionRow {
                model: g.key,
                requests: g.requests,
                tokens: g.total_tokens,
                cost_microdollars: g.cost_microdollars,
            })
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.requests));
        Ok(rows)
    }
}
