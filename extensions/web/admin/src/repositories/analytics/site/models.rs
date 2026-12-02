//! Per-model gateway statistics for the Models tab.
//!
//! One row per model actually served, plus one `unrouted` row standing for
//! every request the gateway rejected before a route was chosen — those carry
//! a NULL `model` and a NULL `provider`, and dropping them would hide exactly
//! the traffic an operator most wants to see.
//!
//! `requested_model` is what the client asked for and `model` is what the
//! route resolved to, so the two differing is a redirect. The count is
//! reported per model rather than summed, because a redirect only means
//! anything beside the model it landed on.


use crate::util::time_range::TimeRange;

use std::collections::HashMap;

use systemprompt::ai::repository::AiRequestDimension;

use super::SiteScope;
use crate::repositories::analytics::ALL_GROUPS;
use crate::repositories::{AnalyticsRepository, RepoError};

#[derive(Debug, Clone)]
pub struct ModelStatsRow {
    pub model: String,
    pub provider: Option<String>,
    pub requests: i64,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub cache_tokens: i64,
    pub reasoning_tokens: i64,
    pub cost_microdollars: i64,
    pub p50_latency_ms: Option<f64>,
    pub p95_latency_ms: Option<f64>,
    pub errors: i64,
    // Why: requests whose `requested_model` differs from the model that served
    // them — the gateway route rewrote the target.
    pub redirected: i64,
    // Why: the bucket for requests with no model at all, which are the ones
    // rejected before a route was chosen.
    pub is_unrouted: bool,
}

impl AnalyticsRepository {
    pub async fn list_model_stats(
        &self,
        range: TimeRange,
        scope: &SiteScope,
    ) -> Result<Vec<ModelStatsRow>, RepoError> {
        let filter = scope.request_filter(range);
        let requests = &self.core.requests;
        let mut providers: HashMap<String, String> = HashMap::new();
        for g in requests
            .aggregate(
                &filter,
                Some(AiRequestDimension::Model),
                Some(AiRequestDimension::Provider),
                ALL_GROUPS,
            )
            .await?
            .into_iter()
            .filter(|g| g.sub_key != "unrouted")
        {
            let entry = providers.entry(g.key).or_insert_with(|| g.sub_key.clone());
            if g.sub_key < *entry {
                *entry = g.sub_key;
            }
        }
        let mut redirected: HashMap<String, i64> = HashMap::new();
        for g in self.list_redirect_groups(&filter).await? {
            *redirected.entry(g.0).or_default() += g.2;
        }
        let mut rows: Vec<ModelStatsRow> = requests
            .aggregate(&filter, Some(AiRequestDimension::Model), None, ALL_GROUPS)
            .await?
            .into_iter()
            .map(|g| ModelStatsRow {
                provider: providers.get(&g.key).cloned(),
                redirected: redirected.get(&g.key).copied().unwrap_or(0),
                is_unrouted: g.key == "unrouted",
                model: g.key,
                requests: g.requests,
                input_tokens: g.input_tokens,
                output_tokens: g.output_tokens,
                cache_tokens: g.cache_read_tokens + g.cache_creation_tokens,
                reasoning_tokens: g.reasoning_tokens,
                cost_microdollars: g.cost_microdollars,
                p50_latency_ms: g.p50_latency_ms,
                p95_latency_ms: g.p95_latency_ms,
                errors: g.errors,
            })
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.requests));
        rows.truncate(200);
        Ok(rows)
    }

    // Why: (served model, requested model, requests) for every request whose
    // route rewrote the model it asked for.
    async fn list_redirect_groups(
        &self,
        filter: &systemprompt::ai::repository::AiRequestFilter,
    ) -> Result<Vec<(String, String, i64)>, RepoError> {
        Ok(self
            .core
            .requests
            .aggregate(
                filter,
                Some(AiRequestDimension::Model),
                Some(AiRequestDimension::RequestedModel),
                ALL_GROUPS,
            )
            .await?
            .into_iter()
            .filter(|g| g.key != "unrouted" && g.sub_key != g.key)
            .map(|g| (g.key, g.sub_key, g.requests))
            .collect())
    }

    pub async fn list_model_redirects(
        &self,
        range: TimeRange,
        scope: &SiteScope,
    ) -> Result<Vec<ModelRedirectRow>, RepoError> {
        let mut rows: Vec<ModelRedirectRow> = self
            .list_redirect_groups(&scope.request_filter(range))
            .await?
            .into_iter()
            .map(
                |(served_model, requested_model, requests)| ModelRedirectRow {
                    requested_model,
                    served_model,
                    requests,
                },
            )
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.requests));
        rows.truncate(50);
        Ok(rows)
    }
}

/// Every requested-model → served-model pair the window contains, so the page
/// can name what a redirect actually did rather than only counting it.
#[derive(Debug, Clone)]
pub struct ModelRedirectRow {
    pub requested_model: String,
    pub served_model: String,
    pub requests: i64,
}
