//! Session and engagement KPI shapes for the traffic page.

use chrono::{DateTime, Utc};
use systemprompt::analytics::repository::{EngagementFilter, HourWindow};

use crate::repositories::{DashboardRepository, RepoError};
use crate::types::TrafficKpis;

impl DashboardRepository {
    pub(super) async fn get_traffic_kpis(
        &self,
        since: DateTime<Utc>,
        previous_since: DateTime<Utc>,
    ) -> Result<TrafficKpis, RepoError> {
        let now = Utc::now();
        let sessions = |from, to| async move {
            self.core
                .overview
                .session_aggregate(HourWindow::covering(from, to)?, None, 1)
                .await
        };
        let count = |rows: Vec<systemprompt::analytics::repository::SessionCount>| {
            rows.into_iter().map(|r| r.sessions).sum::<i64>()
        };
        let current_sessions = count(sessions(since, now).await?);
        let previous_sessions = count(sessions(previous_since, since).await?);
        let engagement = |since, until| EngagementFilter {
            since,
            until,
            page_urls: None,
        };
        let current = self.core.engagement.totals(&engagement(since, now)).await?;
        let previous = self
            .core
            .engagement
            .totals(&engagement(previous_since, since))
            .await?;
        Ok(TrafficKpis {
            sessions_current: current_sessions,
            sessions_previous: previous_sessions,
            page_views_current: current.page_views,
            page_views_previous: previous.page_views,
            avg_time_ms_current: current.avg_time_ms,
            avg_time_ms_previous: previous.avg_time_ms,
            avg_scroll_current: current.avg_scroll_depth,
            avg_scroll_previous: previous.avg_scroll_depth,
            unique_visitors_current: current.engaged_sessions,
            unique_visitors_previous: previous.engaged_sessions,
        })
    }
}
