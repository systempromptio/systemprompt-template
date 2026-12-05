//! The values the request log's filter selects offer.
//!
//! Read for the same window and visibility floor as the rows. Each facet is
//! capped, so a long tail of one-off model names cannot turn a select into a
//! scroll.

use systemprompt::ai::repository::AiRequestDimension;

use crate::repositories::analytics::{ALL_GROUPS, request_filter};
use crate::repositories::scope::SubjectScope;
use crate::repositories::{AnalyticsRepository, RepoError};
use crate::util::time_range::TimeRange;

/// One selectable value and how many rows in the window carry it.
#[derive(Debug, Clone)]
pub struct FacetValue {
    pub kind: String,
    pub value: String,
    pub count: i64,
}

impl AnalyticsRepository {
    pub async fn list_request_facets(
        &self,
        range: TimeRange,
        scope: &SubjectScope,
    ) -> Result<Vec<FacetValue>, RepoError> {
        let filter = request_filter(range, scope);
        let mut facets = Vec::new();
        for (kind, by, cap) in [
            ("model", AiRequestDimension::Model, 60),
            ("provider", AiRequestDimension::Provider, 30),
            ("status", AiRequestDimension::Status, 30),
        ] {
            let mut groups: Vec<FacetValue> = self
                .core
                .requests
                .aggregate(&filter, Some(by), None, ALL_GROUPS)
                .await?
                .into_iter()
                .filter(|g| g.key != "unrouted" || by == AiRequestDimension::Status)
                .map(|g| FacetValue {
                    kind: kind.to_owned(),
                    value: g.key,
                    count: g.requests,
                })
                .collect();
            groups.sort_by_key(|r| std::cmp::Reverse(r.count));
            groups.truncate(cap);
            facets.extend(groups);
        }
        facets.extend(
            self.core
                .requests
                .tool_call_counts(&filter, 60)
                .await?
                .into_iter()
                .map(|t| FacetValue {
                    kind: "tool".to_owned(),
                    value: t.tool_name.as_str().to_owned(),
                    count: t.calls,
                }),
        );
        facets.sort_by(|a, b| {
            a.kind
                .cmp(&b.kind)
                .then(b.count.cmp(&a.count))
                .then_with(|| a.value.cmp(&b.value))
        });
        Ok(facets)
    }
}
