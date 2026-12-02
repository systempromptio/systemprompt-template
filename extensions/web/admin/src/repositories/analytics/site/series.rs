//! Day/week-bucketed usage series feeding the volume and cost trend charts.


use crate::util::time_range::TimeRange;

use systemprompt::models::analytics::TimeBucket;

use super::SiteScope;
use crate::repositories::{AnalyticsRepository, RepoError};

/// `date_trunc` unit, constrained to the two the page offers so the bind can
/// never smuggle an arbitrary unit into the query.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SeriesBucket {
    #[default]
    Day,
    Week,
}

impl SeriesBucket {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
        }
    }

    #[must_use]
    pub const fn time_bucket(self) -> TimeBucket {
        match self {
            Self::Day => TimeBucket::Day,
            Self::Week => TimeBucket::Week,
        }
    }

    #[must_use]
    pub fn from_bucket_param(raw: Option<&str>) -> Self {
        match raw {
            Some("week") => Self::Week,
            _ => Self::Day,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct UsageBucket {
    pub bucket_start: chrono::DateTime<chrono::Utc>,
    pub requests: i64,
    pub errors: i64,
    pub cost_microdollars: i64,
    pub active_users: i64,
}

impl AnalyticsRepository {
    // Why: core gap-fills the series over the window, so quiet days render as
    // gaps rather than disappearing and compressing the x-axis.
    pub async fn list_daily_usage_series(
        &self,
        range: TimeRange,
        scope: &SiteScope,
        bucket: SeriesBucket,
    ) -> Result<Vec<UsageBucket>, RepoError> {
        Ok(self
            .core
            .requests
            .series(&scope.request_filter(range), bucket.time_bucket(), None)
            .await?
            .into_iter()
            .map(|p| UsageBucket {
                bucket_start: p.bucket_start,
                requests: p.requests,
                errors: p.errors,
                cost_microdollars: p.cost_microdollars,
                active_users: p.active_users,
            })
            .collect())
    }
}
