//! Top-actor and top-policy rankings over a sliding window, with display
//! names from core's user store.
//!
//! Ungated for the same reason as [`super::hook_events`]: the governance page's
//! hooks tab renders both rankings, so they are live code in this fork.

use chrono::{Duration, Utc};
use systemprompt::governance::authz::{DecisionDimension, DecisionFilter, DecisionTag};
use systemprompt::identifiers::UserId;

use super::ALL_GROUPS;
use crate::repositories::{GovernanceRepository, RepoError, display_name};
use crate::types::{TopActor, TopPolicy};

fn since(window_seconds: i64) -> DecisionFilter {
    DecisionFilter {
        since: Some(Utc::now() - Duration::seconds(window_seconds)),
        ..DecisionFilter::default()
    }
}

impl GovernanceRepository {
    pub async fn list_top_actors(
        &self,
        window_seconds: i64,
        limit: i64,
    ) -> Result<Vec<TopActor>, RepoError> {
        let mut actors = self
            .core
            .decisions
            .aggregate(
                &since(window_seconds),
                Some(DecisionDimension::User),
                None,
                ALL_GROUPS,
            )
            .await?;
        actors.sort_by(|a, b| b.denied.cmp(&a.denied).then(b.total.cmp(&a.total)));
        actors.truncate(usize::try_from(limit).unwrap_or(0));
        let ids: Vec<UserId> = actors.iter().map(|a| UserId::new(&a.key)).collect();
        let users = self.core.users_by_id(&ids).await?;
        Ok(actors
            .into_iter()
            .map(|a| {
                let user_id = UserId::new(&a.key);
                let user = users.get(&user_id);
                TopActor {
                    display_name: user.map_or_else(|| a.key.clone(), display_name),
                    email: user.map(|u| u.email.clone()),
                    user_id,
                    deny_count: a.denied,
                    secret_count: a.secret_denied,
                    total: a.total,
                }
            })
            .collect())
    }

    pub async fn list_top_policies(
        &self,
        window_seconds: i64,
        limit: i64,
    ) -> Result<Vec<TopPolicy>, RepoError> {
        let filter = DecisionFilter {
            decisions: Some(vec![DecisionTag::Deny]),
            ..since(window_seconds)
        };
        let mut policies = self
            .core
            .decisions
            .aggregate(
                &filter,
                Some(DecisionDimension::Policy),
                Some(DecisionDimension::Tool),
                ALL_GROUPS,
            )
            .await?;
        policies.sort_by_key(|r| std::cmp::Reverse(r.total));
        policies.truncate(usize::try_from(limit).unwrap_or(0));
        Ok(policies
            .into_iter()
            .map(|p| TopPolicy {
                policy: p.key,
                tool_name: p.sub_key,
                hits: p.total,
                distinct_actors: p.distinct_users,
            })
            .collect())
    }
}
