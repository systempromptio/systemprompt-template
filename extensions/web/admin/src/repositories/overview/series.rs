//! The request spine behind the overview's sparkline.
//!
//! A fixed bucket count rather than a fixed bucket width: the sparkline is the
//! same 24-point shape whichever window is picked, so the tile's height never
//! depends on how many hours the reader asked for. At the 24-hour window a
//! bucket is exactly one hour, which is what the tile's caption says.

use systemprompt::ai::repository::AiRequestFilter;

use crate::repositories::{OverviewRepository, RepoError};
use crate::util::time_range::TimeRange;

// Why: how many points the sparkline draws. Fixed, so the tile's shape does
// not change height with the window the reader picked.
pub const BUCKETS: i64 = 24;

impl OverviewRepository {
    pub async fn list_request_buckets(&self, range: TimeRange) -> Result<Vec<i64>, RepoError> {
        let filter = AiRequestFilter {
            since: Some(range.from),
            until: Some(range.to),
            production_only: true,
            ..AiRequestFilter::default()
        };
        Ok(self
            .core
            .requests
            .split_series(&filter, BUCKETS as i32)
            .await?
            .into_iter()
            .map(|p| p.requests)
            .collect())
    }
}
