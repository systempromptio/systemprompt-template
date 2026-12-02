//! Top-users leaderboard for the dashboard's usage tab.

use std::collections::HashMap;

use systemprompt::ai::repository::AiRequestDimension;
use systemprompt::identifiers::UserId;

use crate::util::time_range::TimeRange;

use super::SiteScope;
use crate::repositories::analytics::ALL_GROUPS;
use crate::repositories::{AnalyticsRepository, RepoError, display_name};

/// Sort keys the page offers; anything unrecognised falls back to requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LeaderboardSort {
    #[default]
    Requests,
    Cost,
    Tokens,
    LastActive,
}

impl LeaderboardSort {
    #[must_use]
    pub fn from_sort_param(raw: Option<&str>) -> Self {
        match raw {
            Some("cost") => Self::Cost,
            Some("tokens") => Self::Tokens,
            Some("last_active") => Self::LastActive,
            _ => Self::Requests,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Requests => "requests",
            Self::Cost => "cost",
            Self::Tokens => "tokens",
            Self::LastActive => "last_active",
        }
    }
}

#[derive(Debug, Clone)]
pub struct UserUsageRow {
    pub user_id: UserId,
    pub label: String,
    pub groups: Vec<String>,
    pub requests: i64,
    pub tokens: i64,
    pub cost_microdollars: i64,
    pub last_active: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, Copy)]
pub struct LeaderboardPage {
    pub sort: LeaderboardSort,
    pub limit: i64,
    pub offset: i64,
}

impl AnalyticsRepository {
    pub async fn list_top_users_by_requests(
        &self,
        range: TimeRange,
        scope: &SiteScope,
        page: LeaderboardPage,
    ) -> Result<(Vec<UserUsageRow>, i64), RepoError> {
        let mut groups = self
            .core
            .requests
            .aggregate(
                &scope.request_filter(range),
                Some(AiRequestDimension::User),
                None,
                ALL_GROUPS,
            )
            .await?;
        groups.sort_by(|a, b| {
            let primary = match page.sort {
                LeaderboardSort::Requests => b.requests.cmp(&a.requests),
                LeaderboardSort::Cost => b.cost_microdollars.cmp(&a.cost_microdollars),
                LeaderboardSort::Tokens => b.total_tokens.cmp(&a.total_tokens),
                LeaderboardSort::LastActive => b.last_at.cmp(&a.last_at),
            };
            primary.then(b.requests.cmp(&a.requests))
        });
        let total = i64::try_from(groups.len()).unwrap_or(i64::MAX);
        let page_groups: Vec<_> = groups
            .into_iter()
            .skip(usize::try_from(page.offset.max(0)).unwrap_or(usize::MAX))
            .take(usize::try_from(page.limit.max(0)).unwrap_or(usize::MAX))
            .collect();
        let ids: Vec<UserId> = page_groups.iter().map(|g| UserId::new(&g.key)).collect();
        let users = self.core.users_by_id(&ids).await?;
        let raw: Vec<String> = page_groups.iter().map(|g| g.key.clone()).collect();
        let groups_of: HashMap<String, Vec<String>> = sqlx::query!(
            r#"SELECT user_id AS "user_id!", array_agg(group_id) AS "groups!: Vec<String>"
                 FROM user_groups_of($2) WHERE user_id = ANY($1) GROUP BY user_id"#,
            &raw,
            &self.core.person_ids(Some(ids.as_slice())).await?,
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| (r.user_id, r.groups))
        .collect();
        Ok((
            page_groups
                .into_iter()
                .map(|g| {
                    let user_id = UserId::new(&g.key);
                    UserUsageRow {
                        label: users
                            .get(&user_id)
                            .map_or_else(|| g.key.clone(), display_name),
                        groups: groups_of.get(&g.key).cloned().unwrap_or_default(),
                        user_id,
                        requests: g.requests,
                        tokens: g.total_tokens,
                        cost_microdollars: g.cost_microdollars,
                        last_active: g.last_at,
                    }
                })
                .collect(),
            total,
        ))
    }
}
