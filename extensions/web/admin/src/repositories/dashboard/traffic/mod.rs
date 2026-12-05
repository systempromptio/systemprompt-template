//! Public-site traffic analytics.

use std::collections::{BTreeMap, HashMap};

use chrono::{DateTime, Duration, Utc};
use systemprompt::analytics::repository::{EngagementFilter, HourWindow, SessionDimension};
use systemprompt::models::analytics::TimeBucket;

use crate::repositories::{DashboardRepository, RepoError};

mod kpis;
mod queries;

use crate::types::{
    TopPageDailyBucket, TrafficData, TrafficDevice, TrafficGeo, TrafficSource, TrafficTimeBucket,
    TrafficTopPage,
};

// Why: the referrers that are this site itself, counted as direct visits.
const OWN_DOMAINS: [&str; 2] = ["systemprompt.io", "www.systemprompt.io"];

fn range_params(range: &str) -> (Duration, Duration, TimeBucket) {
    match range {
        "7d" => (Duration::days(7), Duration::days(14), TimeBucket::Day),
        "30d" => (Duration::days(30), Duration::days(60), TimeBucket::Day),
        _ => (Duration::hours(24), Duration::hours(48), TimeBucket::Hour),
    }
}

fn since_now(span: Duration) -> EngagementFilter {
    let until = Utc::now();
    EngagementFilter {
        since: until - span,
        until,
        page_urls: None,
    }
}

fn unknown_if_empty(key: String) -> String {
    if key.is_empty() {
        "Unknown".to_owned()
    } else {
        key
    }
}

impl DashboardRepository {
    pub async fn get_traffic_data(&self, range: &str) -> Result<TrafficData, RepoError> {
        let (span, prev_span, bucket) = range_params(range);
        let now = Utc::now();
        let (since, previous_since) = (now - span, now - prev_span);

        let (
            kpis,
            timeseries,
            sources,
            geo,
            devices,
            top_pages,
            country_timeseries,
            top_pages_daily,
        ) = tokio::try_join!(
            self.get_traffic_kpis(since, previous_since),
            self.list_traffic_timeseries(since, bucket),
            self.list_traffic_sources(since),
            self.list_traffic_geo(since),
            self.list_traffic_devices(since),
            self.list_traffic_top_pages(span),
            self.list_traffic_country_timeseries(since, bucket),
            self.list_top_pages_daily(),
        )?;

        Ok(TrafficData {
            kpis,
            timeseries,
            sources,
            geo,
            devices,
            top_pages,
            country_timeseries,
            top_pages_daily,
        })
    }

    async fn list_traffic_timeseries(
        &self,
        since: DateTime<Utc>,
        bucket: TimeBucket,
    ) -> Result<Vec<TrafficTimeBucket>, RepoError> {
        let now = Utc::now();
        let mut buckets: BTreeMap<DateTime<Utc>, (i64, i64)> = BTreeMap::new();
        for point in self
            .core
            .overview
            .session_series(HourWindow::covering(since, now)?, bucket, None)
            .await?
        {
            buckets.entry(point.bucket_start).or_default().0 += point.sessions;
        }
        let engagement = EngagementFilter {
            since,
            until: now,
            page_urls: None,
        };
        for point in self
            .core
            .engagement
            .series(&engagement, bucket, false)
            .await?
        {
            buckets.entry(point.bucket_start).or_default().1 += point.page_views;
        }
        Ok(buckets
            .into_iter()
            .map(|(bucket, (sessions, page_views))| TrafficTimeBucket {
                bucket,
                sessions,
                page_views,
            })
            .collect())
    }

    async fn sessions_by(
        &self,
        since: DateTime<Utc>,
        by: SessionDimension,
    ) -> Result<Vec<(String, i64)>, RepoError> {
        Ok(self
            .core
            .overview
            .session_aggregate(HourWindow::covering(since, Utc::now())?, Some(by), 100_000)
            .await?
            .into_iter()
            .map(|c| (c.key, c.sessions))
            .collect())
    }

    async fn list_traffic_sources(
        &self,
        since: DateTime<Utc>,
    ) -> Result<Vec<TrafficSource>, RepoError> {
        let mut by_source: HashMap<String, i64> = HashMap::new();
        for (key, sessions) in self.sessions_by(since, SessionDimension::Source).await? {
            let source = if key.is_empty() || OWN_DOMAINS.contains(&key.as_str()) {
                "Direct".to_owned()
            } else {
                key
            };
            *by_source.entry(source).or_default() += sessions;
        }
        let mut rows: Vec<TrafficSource> = by_source
            .into_iter()
            .map(|(source, sessions)| TrafficSource { source, sessions })
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.sessions));
        rows.truncate(10);
        Ok(rows)
    }

    async fn list_traffic_geo(&self, since: DateTime<Utc>) -> Result<Vec<TrafficGeo>, RepoError> {
        let mut rows: Vec<TrafficGeo> = self
            .sessions_by(since, SessionDimension::Country)
            .await?
            .into_iter()
            .map(|(country, sessions)| TrafficGeo {
                country: unknown_if_empty(country),
                sessions,
            })
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.sessions));
        rows.truncate(10);
        Ok(rows)
    }

    async fn list_traffic_devices(
        &self,
        since: DateTime<Utc>,
    ) -> Result<Vec<TrafficDevice>, RepoError> {
        let mut rows: Vec<TrafficDevice> = self
            .sessions_by(since, SessionDimension::Device)
            .await?
            .into_iter()
            .map(|(device, sessions)| TrafficDevice {
                device: unknown_if_empty(device),
                sessions,
            })
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.sessions));
        rows.truncate(10);
        Ok(rows)
    }

    async fn list_traffic_top_pages(
        &self,
        span: Duration,
    ) -> Result<Vec<TrafficTopPage>, RepoError> {
        Ok(self
            .core
            .engagement
            .pages(&since_now(span), 15)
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

    async fn list_top_pages_daily(&self) -> Result<Vec<TopPageDailyBucket>, RepoError> {
        let window = since_now(Duration::days(31));
        let urls: Vec<String> = self
            .core
            .engagement
            .pages(&window, 10)
            .await?
            .into_iter()
            .map(|p| p.page_url)
            .collect();
        let filter = EngagementFilter {
            page_urls: Some(urls),
            ..window
        };
        let mut rows: Vec<TopPageDailyBucket> = self
            .core
            .engagement
            .series(&filter, TimeBucket::Day, true)
            .await?
            .into_iter()
            .map(|p| TopPageDailyBucket {
                page_url: p.page_url,
                day: p.bucket_start.date_naive(),
                views: p.page_views,
                sessions: p.sessions,
                avg_time_ms: p.avg_time_ms,
            })
            .collect();
        rows.sort_by(|a, b| a.page_url.cmp(&b.page_url).then(a.day.cmp(&b.day)));
        Ok(rows)
    }
}
