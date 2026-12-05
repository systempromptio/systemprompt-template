//! Traffic reads.
//!
//! Content performance is served from the precomputed rollup for the ranges the
//! aggregation job materialises, and computed live for any other range.


use std::collections::{BTreeMap, HashMap};

use chrono::{DateTime, Duration, DurationRound, Utc};
use systemprompt::analytics::repository::{EngagementFilter, HourWindow, SessionDimension};
use systemprompt::content::repository::PerformanceWindow;
use systemprompt::models::analytics::TimeBucket;

use crate::repositories::{DashboardRepository, RepoError};
use crate::types::{
    ContentPerformanceRow, RealtimePulse, TRAFFIC_RANGE_30D, TRAFFIC_RANGE_YESTERDAY,
    TrafficCountryBucket, TrafficTopPage,
};

fn today_start(now: DateTime<Utc>) -> DateTime<Utc> {
    now.duration_trunc(Duration::days(1)).unwrap_or(now)
}

const fn engagement(since: DateTime<Utc>, until: DateTime<Utc>) -> EngagementFilter {
    EngagementFilter {
        since,
        until,
        page_urls: None,
    }
}

impl DashboardRepository {
    pub async fn get_realtime_pulse(&self) -> Result<RealtimePulse, RepoError> {
        let now = Utc::now();
        let hour = now.duration_trunc(Duration::hours(1)).unwrap_or(now);
        let sessions_this_hour = self
            .core
            .overview
            .session_aggregate(HourWindow::covering(hour, now)?, None, 1)
            .await?
            .into_iter()
            .map(|c| c.sessions)
            .sum();
        let page_views_this_hour = self
            .core
            .engagement
            .totals(&engagement(hour, now))
            .await?
            .page_views;
        let unique_visitors_today = self
            .core
            .engagement
            .totals(&engagement(today_start(now), now))
            .await?
            .sessions;
        Ok(RealtimePulse {
            sessions_this_hour,
            page_views_this_hour,
            unique_visitors_today,
        })
    }

    pub async fn list_top_pages_today(&self) -> Result<Vec<TrafficTopPage>, RepoError> {
        let now = Utc::now();
        Ok(self
            .core
            .engagement
            .pages(&engagement(today_start(now), now), 3)
            .await?
            .into_iter()
            .map(|p| TrafficTopPage {
                page_url: p.page_url,
                events: p.page_views,
                sessions: p.sessions,
                avg_time_ms: p.avg_time_ms,
            })
            .collect())
    }

    pub async fn list_traffic_country_timeseries(
        &self,
        since: DateTime<Utc>,
        bucket: TimeBucket,
    ) -> Result<Vec<TrafficCountryBucket>, RepoError> {
        let now = Utc::now();
        let country = |key: String| {
            if key.is_empty() {
                "Unknown".to_owned()
            } else {
                key
            }
        };
        let mut ranked = self
            .core
            .overview
            .session_aggregate(
                HourWindow::covering(since, now)?,
                Some(SessionDimension::Country),
                100_000,
            )
            .await?;
        ranked.sort_by_key(|r| std::cmp::Reverse(r.sessions));
        let top: Vec<String> = ranked
            .into_iter()
            .take(10)
            .map(|c| country(c.key))
            .collect();
        let mut folded: BTreeMap<(DateTime<Utc>, String), i64> = BTreeMap::new();
        for point in self
            .core
            .overview
            .session_series(
                HourWindow::covering(since, now)?,
                bucket,
                Some(SessionDimension::Country),
            )
            .await?
        {
            let name = country(point.key);
            let name = if top.contains(&name) {
                name
            } else {
                "Other".to_owned()
            };
            *folded.entry((point.bucket_start, name)).or_default() += point.sessions;
        }
        let mut rows: Vec<TrafficCountryBucket> = folded
            .into_iter()
            .map(|((bucket, country), sessions)| TrafficCountryBucket {
                bucket,
                country,
                sessions,
            })
            .collect();
        rows.sort_by(|a, b| a.bucket.cmp(&b.bucket).then(b.sessions.cmp(&a.sessions)));
        Ok(rows)
    }

    pub async fn list_content_performance(
        &self,
        content_range: &str,
    ) -> Result<Vec<ContentPerformanceRow>, RepoError> {
        match content_range {
            "7d" | "30d" => {
                self.list_content_performance_precomputed(content_range)
                    .await
            },
            _ => self.list_content_performance_live(content_range).await,
        }
    }

    async fn list_content_performance_precomputed(
        &self,
        content_range: &str,
    ) -> Result<Vec<ContentPerformanceRow>, RepoError> {
        let window = if content_range == TRAFFIC_RANGE_30D {
            PerformanceWindow::Last30Days
        } else {
            PerformanceWindow::Last7Days
        };
        Ok(self
            .core
            .content
            .list_top_performance(window, 10)
            .await?
            .into_iter()
            .filter(|p| p.views > 0)
            .map(|p| ContentPerformanceRow {
                title: p.title,
                views: p.views,
                trend: p.trend_direction,
                avg_time_seconds: p.avg_time_on_page_seconds,
            })
            .collect())
    }

    async fn list_content_performance_live(
        &self,
        content_range: &str,
    ) -> Result<Vec<ContentPerformanceRow>, RepoError> {
        let now = Utc::now();
        let (since, until) = if content_range == TRAFFIC_RANGE_YESTERDAY {
            let today = today_start(now);
            (today - Duration::days(1), today)
        } else if content_range == "1h" {
            (now - Duration::hours(1), now)
        } else {
            (now - Duration::hours(24), now)
        };
        let titles: HashMap<String, String> = self
            .core
            .content
            .list_all(i64::MAX, 0)
            .await?
            .into_iter()
            .map(|c| (format!("/{}/{}", c.source_id, c.slug), c.title))
            .collect();
        let mut by_title: HashMap<String, (i64, f64)> = HashMap::new();
        for page in self
            .core
            .engagement
            .pages(&engagement(since, until), i64::MAX)
            .await?
        {
            let title = titles.get(&page.page_url).cloned().unwrap_or(page.page_url);
            let entry = by_title.entry(title).or_default();
            entry.0 += page.page_views;
            entry.1 = page.avg_time_ms.mul_add(page.page_views as f64, entry.1);
        }
        let mut rows: Vec<ContentPerformanceRow> = by_title
            .into_iter()
            .map(|(title, (views, weighted_ms))| ContentPerformanceRow {
                title,
                views,
                trend: None,
                avg_time_seconds: if views > 0 {
                    weighted_ms / views as f64 / 1000.0
                } else {
                    0.0
                },
            })
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.views));
        rows.truncate(10);
        Ok(rows)
    }
}
