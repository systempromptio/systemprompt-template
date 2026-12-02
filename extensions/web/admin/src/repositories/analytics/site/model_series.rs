//! Cost-by-model over time, feeding the stacked bar beside the model pie.
//!
//! The top six models by window cost keep their own series; the tail folds
//! into "Other", matching the pie's fold so the seven chart color tokens
//! always suffice and model→color agrees between the two charts. Rows come
//! back sparse (no zero-filling here) — the view pivots them onto the same
//! bucket spine as the fetched usage series, which is authoritative.


use crate::util::time_range::TimeRange;

use systemprompt::ai::repository::AiRequestDimension;

use super::SiteScope;
use super::series::SeriesBucket;
use crate::repositories::analytics::ALL_GROUPS;
use crate::repositories::{AnalyticsRepository, RepoError};

#[derive(Debug, Clone)]
pub struct ModelCostBucket {
    pub bucket_start: chrono::DateTime<chrono::Utc>,
    pub model: String,
    pub cost_microdollars: i64,
    pub requests: i64,
}

impl AnalyticsRepository {
    pub async fn list_model_cost_series(
        &self,
        range: TimeRange,
        scope: &SiteScope,
        bucket: SeriesBucket,
    ) -> Result<Vec<ModelCostBucket>, RepoError> {
        let filter = scope.request_filter(range);
        let mut ranked = self
            .core
            .requests
            .aggregate(&filter, Some(AiRequestDimension::Model), None, ALL_GROUPS)
            .await?;
        ranked.sort_by_key(|r| std::cmp::Reverse(r.cost_microdollars));
        let top: Vec<String> = ranked.into_iter().take(6).map(|g| g.key).collect();
        let mut folded: std::collections::BTreeMap<
            (chrono::DateTime<chrono::Utc>, String),
            (i64, i64),
        > = std::collections::BTreeMap::new();
        for point in self
            .core
            .requests
            .series(
                &filter,
                bucket.time_bucket(),
                Some(AiRequestDimension::Model),
            )
            .await?
            .into_iter()
            .filter(|p| p.requests > 0)
        {
            let model = if top.contains(&point.key) {
                point.key
            } else {
                "Other".to_owned()
            };
            let entry = folded.entry((point.bucket_start, model)).or_default();
            entry.0 += point.cost_microdollars;
            entry.1 += point.requests;
        }
        Ok(folded
            .into_iter()
            .map(
                |((bucket_start, model), (cost_microdollars, requests))| ModelCostBucket {
                    bucket_start,
                    model,
                    cost_microdollars,
                    requests,
                },
            )
            .collect())
    }
}
