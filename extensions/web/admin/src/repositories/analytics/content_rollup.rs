//! Per-content engagement rollups written by the analytics job.
//!
//! A content item's page is `/{source}/{slug}`; its views are core's
//! engagement page views on that URL, over all time and the trailing 7 and 30
//! days, and the rollup is written back through core's content repository.

use std::collections::HashMap;

use chrono::{DateTime, Duration, Utc};
use systemprompt::analytics::repository::{EngagementFilter, PageEngagement};
use systemprompt::content::repository::ContentPerformanceUpdate;
use systemprompt::identifiers::ContentId;

use crate::repositories::{AnalyticsRepository, RepoError};

// Why: the content sources whose pages are routed at `/{source}/{slug}`.
const CONTENT_SOURCES: [&str; 4] = ["blog", "documentation", "playbooks", "legal"];

#[derive(Debug)]
pub struct ContentRollupRow {
    pub content_id: ContentId,
    pub total_views: i64,
    pub unique_visitors: i64,
    pub avg_time_seconds: f64,
    pub views_7d: i64,
    pub views_30d: i64,
}

impl AnalyticsRepository {
    async fn page_views(
        &self,
        since: DateTime<Utc>,
        urls: &[String],
    ) -> Result<HashMap<String, PageEngagement>, RepoError> {
        let filter = EngagementFilter {
            since,
            until: Utc::now(),
            page_urls: Some(urls.to_vec()),
        };
        let limit = i64::try_from(urls.len()).unwrap_or(i64::MAX);
        Ok(self
            .core
            .engagement
            .pages(&filter, limit)
            .await?
            .into_iter()
            .map(|p| (p.page_url.clone(), p))
            .collect())
    }

    pub async fn aggregate_engagement_stats(&self) -> Result<Vec<ContentRollupRow>, RepoError> {
        let content: HashMap<String, ContentId> = self
            .core
            .content
            .list_all(i64::MAX, 0)
            .await?
            .into_iter()
            .filter(|c| CONTENT_SOURCES.contains(&c.source_id.as_str()))
            .map(|c| (format!("/{}/{}", c.source_id, c.slug), c.id))
            .collect();
        let urls: Vec<String> = content.keys().cloned().collect();
        let now = Utc::now();
        let all = self.page_views(DateTime::<Utc>::UNIX_EPOCH, &urls).await?;
        let week = self.page_views(now - Duration::days(7), &urls).await?;
        let month = self.page_views(now - Duration::days(30), &urls).await?;
        let views = |pages: &HashMap<String, PageEngagement>, url: &str| {
            pages.get(url).map_or(0, |p| p.page_views)
        };
        Ok(all
            .iter()
            .filter_map(|(url, page)| {
                Some(ContentRollupRow {
                    content_id: content.get(url)?.clone(),
                    total_views: page.page_views,
                    unique_visitors: page.sessions,
                    avg_time_seconds: page.avg_time_ms / 1000.0,
                    views_7d: views(&week, url),
                    views_30d: views(&month, url),
                })
            })
            .collect())
    }

    pub async fn upsert_metrics(&self, update: &ContentPerformanceUpdate) -> Result<(), RepoError> {
        Ok(self.core.content.upsert_performance(update).await?)
    }
}
