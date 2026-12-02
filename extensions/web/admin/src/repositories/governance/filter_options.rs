//! Distinct-value lookups for the identity-filter-ribbon partial.
//!
//! Aggregated over a `TimeRange` from core's decision ledger so the dropdowns
//! only show identities, agents, scopes, policies, and decisions that actually
//! appear in the user's current view.

use serde::Serialize;
use systemprompt::governance::authz::{DecisionDimension, DecisionFilter};
use systemprompt::identifiers::UserId;

use crate::repositories::{GovernanceRepository, RepoError, display_name};
use crate::util::time_range::TimeRange;

#[derive(Debug, Clone, Serialize)]
pub struct FilterOption {
    pub id: String,
    pub label: String,
    pub count: i64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct FilterOptions {
    pub users: Vec<FilterOption>,
    pub agents: Vec<FilterOption>,
    pub agent_scopes: Vec<FilterOption>,
    pub policies: Vec<FilterOption>,
    pub decisions: Vec<FilterOption>,
}

const PER_FACET_LIMIT: i64 = 100;

impl GovernanceRepository {
    pub async fn get_filter_options(&self, range: TimeRange) -> Result<FilterOptions, RepoError> {
        let mut users = self
            .facet(range, DecisionDimension::User, PER_FACET_LIMIT)
            .await?;
        let ids: Vec<UserId> = users.iter().map(|u| UserId::new(&u.id)).collect();
        let found = self.core.users_by_id(&ids).await?;
        for user in &mut users {
            if let Some(u) = found.get(&UserId::new(&user.id)) {
                user.label = display_name(u);
            }
        }
        Ok(FilterOptions {
            users,
            agents: self
                .facet(range, DecisionDimension::Agent, PER_FACET_LIMIT)
                .await?,
            agent_scopes: self
                .facet(range, DecisionDimension::AgentScope, PER_FACET_LIMIT)
                .await?,
            policies: self
                .facet(range, DecisionDimension::Policy, PER_FACET_LIMIT)
                .await?,
            decisions: self
                .facet(range, DecisionDimension::Decision, super::ALL_GROUPS)
                .await?,
        })
    }

    async fn facet(
        &self,
        range: TimeRange,
        by: DecisionDimension,
        limit: i64,
    ) -> Result<Vec<FilterOption>, RepoError> {
        let filter = DecisionFilter {
            since: Some(range.from),
            until: Some(range.to),
            ..DecisionFilter::default()
        };
        Ok(self
            .core
            .decisions
            .aggregate(&filter, Some(by), None, limit)
            .await?
            .into_iter()
            .filter(|a| !a.key.is_empty())
            .map(|a| FilterOption {
                label: a.key.clone(),
                id: a.key,
                count: a.total,
            })
            .collect())
    }
}
