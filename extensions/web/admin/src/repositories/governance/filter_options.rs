//! Distinct-value lookups for the identity-filter-ribbon partial.
//!
//! Aggregated over a `TimeRange` so the dropdowns only show identities,
//! agents, scopes, policies, and decisions that actually appear in the user's
//! current view. Everything here reads `governance_decisions`; tenancy is no
//! longer a request-level column anywhere (core dropped
//! `ai_requests.tenant_id`) — project scoping is derived through
//! `user_profile_ext` instead.

use serde::Serialize;

use crate::repositories::GovernanceRepository;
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
    pub async fn get_filter_options(&self, range: TimeRange) -> Result<FilterOptions, sqlx::Error> {
        let users = self.list_users(range).await?;
        let agents = self.list_agents(range).await?;
        let agent_scopes = self.list_agent_scopes(range).await?;
        let policies = self.list_policies(range).await?;
        let decisions = self.list_decisions(range).await?;

        Ok(FilterOptions {
            users,
            agents,
            agent_scopes,
            policies,
            decisions,
        })
    }

    async fn list_users(&self, range: TimeRange) -> Result<Vec<FilterOption>, sqlx::Error> {
        Ok(sqlx::query!(
            r#"SELECT g.user_id as "id!",
                  COALESCE(u.display_name, u.full_name, u.name, u.email, g.user_id) as "label!",
                  COUNT(*)::bigint as "count!"
           FROM governance_decisions g
           LEFT JOIN users u ON u.id = g.user_id
           WHERE g.created_at >= $1 AND g.created_at < $2
           GROUP BY g.user_id, u.display_name, u.full_name, u.name, u.email
           ORDER BY COUNT(*) DESC
           LIMIT $3"#,
            range.from,
            range.to,
            PER_FACET_LIMIT,
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| FilterOption {
            id: r.id,
            label: r.label,
            count: r.count,
        })
        .collect())
    }

    async fn list_agents(&self, range: TimeRange) -> Result<Vec<FilterOption>, sqlx::Error> {
        Ok(sqlx::query!(
            r#"SELECT agent_id as "id!",
                  agent_id as "label!",
                  COUNT(*)::bigint as "count!"
           FROM governance_decisions
           WHERE agent_id IS NOT NULL
             AND created_at >= $1 AND created_at < $2
           GROUP BY agent_id
           ORDER BY COUNT(*) DESC
           LIMIT $3"#,
            range.from,
            range.to,
            PER_FACET_LIMIT,
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| FilterOption {
            id: r.id,
            label: r.label,
            count: r.count,
        })
        .collect())
    }

    async fn list_agent_scopes(&self, range: TimeRange) -> Result<Vec<FilterOption>, sqlx::Error> {
        Ok(sqlx::query!(
            r#"SELECT agent_scope as "id!",
                  agent_scope as "label!",
                  COUNT(*)::bigint as "count!"
           FROM governance_decisions
           WHERE agent_scope IS NOT NULL
             AND created_at >= $1 AND created_at < $2
           GROUP BY agent_scope
           ORDER BY COUNT(*) DESC
           LIMIT $3"#,
            range.from,
            range.to,
            PER_FACET_LIMIT,
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| FilterOption {
            id: r.id,
            label: r.label,
            count: r.count,
        })
        .collect())
    }

    async fn list_policies(&self, range: TimeRange) -> Result<Vec<FilterOption>, sqlx::Error> {
        Ok(sqlx::query!(
            r#"SELECT policy as "id!",
                  policy as "label!",
                  COUNT(*)::bigint as "count!"
           FROM governance_decisions
           WHERE created_at >= $1 AND created_at < $2
           GROUP BY policy
           ORDER BY COUNT(*) DESC
           LIMIT $3"#,
            range.from,
            range.to,
            PER_FACET_LIMIT,
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| FilterOption {
            id: r.id,
            label: r.label,
            count: r.count,
        })
        .collect())
    }

    async fn list_decisions(&self, range: TimeRange) -> Result<Vec<FilterOption>, sqlx::Error> {
        Ok(sqlx::query!(
            r#"SELECT decision as "id!",
                  decision as "label!",
                  COUNT(*)::bigint as "count!"
           FROM governance_decisions
           WHERE created_at >= $1 AND created_at < $2
           GROUP BY decision
           ORDER BY COUNT(*) DESC"#,
            range.from,
            range.to,
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| FilterOption {
            id: r.id,
            label: r.label,
            count: r.count,
        })
        .collect())
    }
}
