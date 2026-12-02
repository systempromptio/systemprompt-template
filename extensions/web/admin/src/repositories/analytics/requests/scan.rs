//! The rows one request-log filter matches: core's request analytics narrowed
//! by the filter fields core takes, then by the ones it does not (the
//! `unrouted` sentinel, the search box, an agent, a tool, a primary group or
//! project) in Rust. The tiles and the table read the same set, so the numbers
//! above the table always name what it holds.

use std::collections::{HashMap, HashSet};
use std::str::FromStr;

use systemprompt::ai::repository::{AiRequestFilter, AiRequestRow};
use systemprompt::governance::authz::{DecisionDimension, DecisionFilter};
use systemprompt::identifiers::{AiRequestId, TraceId, UserId};
use systemprompt::traits::RequestStatus;

use super::RequestFilter;
use crate::ids::{GroupId, ProjectId};
use crate::repositories::analytics::ALL_GROUPS;
use crate::repositories::{AnalyticsRepository, RepoError};
use crate::util::time_range::TimeRange;

// Why: the most rows one filtered window is read whole for; a window past it
// is narrowed by its newest rows.
const SCAN_CAP: i64 = 50_000;

#[derive(Debug, Clone, Default)]
pub(super) struct Placement {
    pub group_id: Option<GroupId>,
    pub group_name: Option<String>,
    pub project_id: Option<ProjectId>,
    pub project_name: Option<String>,
}

const UNROUTED: &str = "unrouted";

fn matches_route(filter: Option<&str>, value: Option<&str>) -> bool {
    filter != Some(UNROUTED) || value.is_none()
}

// Why: an empty list when the filter names a user outside the visibility
// floor, which core reads as "no user matches"; `None` is every user.
fn scoped_users(
    filter: &RequestFilter,
    attribution: &HashMap<String, Placement>,
) -> Option<Vec<UserId>> {
    let mut user_ids = filter.scope.user_ids();
    if let Some(user) = &filter.user_id {
        user_ids = match user_ids {
            Some(ids) if !ids.contains(user) => Some(Vec::new()),
            _ => Some(vec![user.clone()]),
        };
    }
    if filter.group.is_some() || filter.project.is_some() {
        let attributed: Vec<UserId> = attribution
            .iter()
            .filter(|(_, a)| {
                filter
                    .group
                    .as_deref()
                    .is_none_or(|g| a.group_id.as_ref().is_some_and(|id| id.as_str() == g))
                    && filter
                        .project
                        .as_deref()
                        .is_none_or(|p| a.project_id.as_ref().is_some_and(|id| id.as_str() == p))
            })
            .map(|(user, _)| UserId::new(user))
            .collect();
        user_ids = Some(match user_ids {
            Some(ids) => attributed.into_iter().filter(|u| ids.contains(u)).collect(),
            None => attributed,
        });
    }
    user_ids
}

impl AnalyticsRepository {
    pub(super) async fn attributions(&self) -> Result<HashMap<String, Placement>, RepoError> {
        Ok(sqlx::query!(
            r#"SELECT sd.user_id, sd.primary_group_id AS "group_id?: GroupId", g.name AS "group_name?",
                  sd.primary_project_id AS "project_id?: ProjectId", p.name AS "project_name?"
             FROM user_scope_defaults sd
             LEFT JOIN groups g ON g.id = sd.primary_group_id
             LEFT JOIN projects p ON p.id = sd.primary_project_id"#
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| {
            (
                r.user_id,
                Placement {
                    group_id: r.group_id,
                    group_name: r.group_name,
                    project_id: r.project_id,
                    project_name: r.project_name,
                },
            )
        })
        .collect())
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one core list narrowed by every filter field core does not take"
    )]
    pub(super) async fn matching_requests(
        &self,
        filter: &RequestFilter,
        range: TimeRange,
        attribution: &HashMap<String, Placement>,
    ) -> Result<Vec<AiRequestRow>, RepoError> {
        let user_ids = scoped_users(filter, attribution);
        let statuses = match filter.status.as_deref() {
            None => None,
            Some(s) => match RequestStatus::from_str(s) {
                Ok(status) => Some(vec![status]),
                Err(_) => return Ok(Vec::new()),
            },
        };
        let routed = |v: &Option<String>| v.clone().filter(|m| m != UNROUTED);
        let core_filter = AiRequestFilter {
            since: Some(range.from),
            until: Some(range.to),
            user_ids,
            statuses,
            model: routed(&filter.model),
            provider: routed(&filter.provider),
            ..AiRequestFilter::default()
        };
        let search = filter
            .search
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(str::to_lowercase);
        let hit = |v: Option<&str>, term: &str| v.is_some_and(|v| v.to_lowercase().contains(term));
        let mut rows: Vec<AiRequestRow> = self
            .core
            .requests
            .list(&core_filter, SCAN_CAP, 0)
            .await?
            .into_iter()
            .filter(|r| {
                matches_route(filter.model.as_deref(), r.model.as_deref())
                    && matches_route(filter.provider.as_deref(), r.provider.as_deref())
                    && search.as_deref().is_none_or(|t| {
                        hit(Some(r.user_id.as_str()), t)
                            || hit(r.model.as_deref(), t)
                            || hit(r.provider.as_deref(), t)
                            || hit(r.error_message.as_deref(), t)
                            || hit(r.trace_id.as_ref().map(TraceId::as_str), t)
                    })
            })
            .collect();
        if let Some(agent) = &filter.agent_id {
            let by_agent = DecisionFilter {
                agent_id: Some(agent.clone()),
                ..DecisionFilter::default()
            };
            let sessions: HashSet<String> = self
                .core
                .decisions
                .aggregate(
                    &by_agent,
                    Some(DecisionDimension::Session),
                    None,
                    ALL_GROUPS,
                )
                .await?
                .into_iter()
                .map(|g| g.key)
                .collect();
            rows.retain(|r| {
                r.session_id
                    .as_ref()
                    .is_some_and(|s| sessions.contains(s.as_str()))
            });
        }
        if let Some(tool) = &filter.tool {
            let ids: Vec<AiRequestId> = rows.iter().map(|r| r.id.clone()).collect();
            let asked: HashSet<AiRequestId> = self
                .core
                .ai_requests
                .list_tool_calls_for_requests(&ids)
                .await?
                .into_iter()
                .filter(|c| c.tool_name.as_str() == tool)
                .map(|c| c.request_id)
                .collect();
            rows.retain(|r| asked.contains(&r.id));
        }
        Ok(rows)
    }
}
