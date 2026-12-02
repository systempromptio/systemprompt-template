//! Assembles the dashboard landing page in a single pass.

use std::collections::HashMap;

use systemprompt::identifiers::{Email, PluginId, SessionId, UserId};
use systemprompt::users::User;

use crate::repositories::scope::SubjectScope;
use crate::repositories::{DashboardRepository, RepoError, display_name};
#[cfg(feature = "content")]
use crate::types::DashboardSiteTraffic;
#[cfg(feature = "mcp")]
use crate::types::DashboardToolActivity;
use crate::types::{DashboardData, EventFeedRow, EventsQuery, EventsResponse};

/// The windows the dashboard's charts and traffic panels read.
#[derive(Debug, Clone, Copy)]
pub struct DashboardWindows<'a> {
    pub chart_interval: &'a str,
    pub chart_bucket: &'a str,
    pub traffic_range: &'a str,
    pub content_range: &'a str,
}

// Why: the people whose email or display name holds the search term, so the
// event search can match a name core stores without reading its table.
fn matching_people(people: &HashMap<UserId, User>, term: Option<&str>) -> Vec<String> {
    let Some(term) = term else {
        return Vec::new();
    };
    people
        .values()
        .filter(|u| {
            u.email.to_lowercase().contains(term)
                || u.display_name
                    .as_deref()
                    .is_some_and(|d| d.to_lowercase().contains(term))
        })
        .map(|u| u.id.to_string())
        .collect()
}

impl DashboardRepository {
    pub async fn get_dashboard_data(
        &self,
        #[cfg_attr(
            not(any(feature = "mcp", feature = "content")),
            expect(
                unused_variables,
                reason = "the windows size panels this build does not compile"
            )
        )]
        windows: DashboardWindows<'_>,
    ) -> Result<DashboardData, RepoError> {
        Ok(DashboardData {
            timeline: crate::repositories::UsersRepository {
                pool: self.pool.clone(),
                core: std::sync::Arc::clone(&self.core),
            }
            .list_timeline(&SubjectScope::All)
            .await?,
            #[cfg(feature = "mcp")]
            tools: self
                .get_tool_activity(windows.chart_interval, windows.chart_bucket)
                .await?,
            #[cfg(feature = "content")]
            site: self
                .get_site_traffic(windows.traffic_range, windows.content_range)
                .await,
        })
    }

    #[cfg(feature = "mcp")]
    async fn get_tool_activity(
        &self,
        chart_interval: &str,
        chart_bucket: &str,
    ) -> Result<DashboardToolActivity, RepoError> {
        let (
            top_users,
            popular_skills,
            hourly_activity,
            stats,
            usage_timeseries,
            active_users_24h,
            tool_success_rates,
        ) = tokio::try_join!(
            self.list_top_users(),
            self.list_popular_skills(),
            self.list_hourly_activity(),
            self.get_activity_stats(),
            self.list_usage_timeseries(chart_interval, chart_bucket),
            self.get_active_users_24h(),
            self.list_tool_success_rates(),
        )?;
        let recent_mcp_errors = self.list_recent_mcp_errors().await.unwrap_or_else(|e| {
            tracing::error!(error = %e, "Failed to fetch recent MCP errors");
            vec![]
        });
        Ok(DashboardToolActivity {
            top_users,
            popular_skills,
            hourly_activity,
            stats,
            usage_timeseries,
            active_users_24h,
            tool_success_rates,
            recent_mcp_errors,
        })
    }

    #[cfg(feature = "content")]
    async fn get_site_traffic(
        &self,
        traffic_range: &str,
        content_range: &str,
    ) -> DashboardSiteTraffic {
        let (traffic, top_pages_today, realtime_pulse, content_performance) = tokio::join!(
            async {
                self.get_traffic_data(traffic_range)
                    .await
                    .map_err(|e| {
                        tracing::error!(error = %e, "Failed to fetch traffic data for dashboard");
                        e
                    })
                    .ok()
            },
            async {
                self.list_top_pages_today().await.unwrap_or_else(|e| {
                    tracing::error!(error = %e, "Failed to fetch top pages today");
                    vec![]
                })
            },
            async {
                self.get_realtime_pulse()
                    .await
                    .map_err(|e| {
                        tracing::error!(error = %e, "Failed to fetch realtime pulse");
                        e
                    })
                    .ok()
            },
            async {
                self.list_content_performance(content_range)
                    .await
                    .unwrap_or_else(|e| {
                        tracing::error!(error = %e, "Failed to fetch content performance");
                        vec![]
                    })
            },
        );
        DashboardSiteTraffic {
            traffic,
            top_pages_today,
            realtime_pulse,
            content_performance,
        }
    }

    // Why: lint-ok: repository-naming — EventsResponse is a page of rows plus its
    // total.
    #[expect(
        clippy::too_many_lines,
        reason = "the page and its count share one predicate written twice"
    )]
    pub async fn list_events(&self, query: &EventsQuery) -> Result<EventsResponse, RepoError> {
        let term = query
            .search
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(str::to_lowercase);
        let search_pattern = term.as_deref().map(|s| format!("%{s}%"));
        let event_type = query.event_type.as_deref();
        // Why: limit/offset arrive as raw i64 query params; Postgres rejects a
        // negative LIMIT outright, turning ?limit=-1 into a 500.
        let limit = query.limit.clamp(1, 500);
        let offset = query.offset.max(0);

        let people = self.core.people().await?;
        let ids: Vec<String> = people.keys().map(ToString::to_string).collect();
        let named = matching_people(&people, term.as_deref());

        let total = sqlx::query_scalar!(
            r#"SELECT COALESCE(COUNT(*), 0)::BIGINT AS "count!"
           FROM plugin_usage_events p
           WHERE p.user_id = ANY($3)
             AND ($1::text IS NULL
                  OR p.id ILIKE $1
                  OR p.user_id = ANY($4)
                  OR p.tool_name ILIKE $1
                  OR p.event_type ILIKE $1
                  OR p.session_id ILIKE $1)
             AND ($2::text IS NULL OR p.event_type = $2)"#,
            search_pattern.as_deref(),
            event_type,
            &ids,
            &named,
        )
        .fetch_one(&self.pool)
        .await?;

        let rows = sqlx::query!(
            r#"SELECT
            p.id AS "id!",
            p.user_id AS "user_id!: UserId",
            p.session_id AS "session_id!: SessionId",
            p.event_type AS "event_type!",
            p.tool_name,
            p.plugin_id AS "plugin_id?: PluginId",
            COALESCE(p.metadata, '{}'::jsonb) AS "metadata!",
            p.created_at AS "created_at!"
        FROM plugin_usage_events p
        WHERE p.user_id = ANY($5)
          AND ($1::text IS NULL
               OR p.id ILIKE $1
               OR p.user_id = ANY($6)
               OR p.tool_name ILIKE $1
               OR p.event_type ILIKE $1
               OR p.session_id ILIKE $1)
          AND ($2::text IS NULL OR p.event_type = $2)
        ORDER BY p.created_at DESC
        LIMIT $3 OFFSET $4"#,
            search_pattern.as_deref(),
            event_type,
            limit,
            offset,
            &ids,
            &named,
        )
        .fetch_all(&self.pool)
        .await?;
        let events = rows
            .into_iter()
            .map(|r| {
                let user = people.get(&r.user_id);
                EventFeedRow {
                    display_name: user.map_or_else(|| r.user_id.to_string(), display_name),
                    email: user.and_then(|u| Email::try_new(u.email.clone()).ok()),
                    id: r.id,
                    user_id: r.user_id,
                    session_id: r.session_id,
                    event_type: r.event_type,
                    tool_name: r.tool_name,
                    plugin_id: r.plugin_id,
                    metadata: r.metadata,
                    created_at: r.created_at,
                }
            })
            .collect();

        Ok(EventsResponse {
            events,
            total,
            limit,
            offset,
        })
    }
}
