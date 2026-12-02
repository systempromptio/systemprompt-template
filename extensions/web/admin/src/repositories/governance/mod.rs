//! Persistence for the governance record — what actually happened.
//!
//! Every tool-call decision, the policies that produced it, and the rollups the
//! audit pages read are served from here. Rows are append-only history: nothing
//! in this module changes what is allowed, only what was decided.
//!
//! The configured side of that pairing — gateway routes, agent definitions,
//! the access-control YAML — lives in [`super::config`].

/// The window of a paged read: how many rows, starting where.
#[derive(Debug, Clone, Copy)]
pub struct PageSlice {
    pub limit: i64,
    pub offset: i64,
}

impl PageSlice {
    #[must_use]
    pub const fn first(limit: i64) -> Self {
        Self { limit, offset: 0 }
    }
}

/// How a page of decisions is ordered and windowed.
#[derive(Debug, Clone, Copy)]
pub struct DecisionPage {
    pub sort: decision_log::DecisionSort,
    pub slice: PageSlice,
}

pub mod approvals;
pub mod chain;
pub mod counts;
pub mod decision_calls;
pub mod decision_log;
pub mod decisions;
pub mod filter_options;
#[cfg(feature = "gateway")]
pub mod findings;
pub mod hook_events;
pub mod rankings;
pub mod resolve;
pub mod secret_audit_log;
pub mod suggest;

#[derive(Debug, Clone, Copy, Default)]
pub struct GovernanceCounts {
    pub total: i64,
    pub allowed: i64,
    pub denied: i64,
    pub secret_breaches: i64,
}

#[derive(Debug, Clone)]
pub struct PerPolicyCounts {
    pub policy: String,
    pub allowed: i64,
    pub denied: i64,
    pub last_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl crate::repositories::GovernanceRepository {
    pub async fn record_decision(
        &self,
        audit: &systemprompt::governance::policy::DecisionAudit,
    ) -> Result<(), systemprompt::traits::RepositoryError> {
        systemprompt::governance::policy::record_decision(&self.pool, audit).await
    }

    pub async fn insert_governance_decision(
        &self,
        record: &systemprompt::governance::authz::GovernanceDecisionRecord<'_>,
    ) -> Result<(), systemprompt::traits::RepositoryError> {
        systemprompt::governance::authz::insert_governance_decision(&self.pool, record).await
    }

    pub async fn list_user_governance_decisions(
        &self,
        user_id: &systemprompt::identifiers::UserId,
        session_id: Option<&systemprompt::identifiers::SessionId>,
        before: Option<chrono::DateTime<chrono::Utc>>,
        limit: i64,
    ) -> Result<
        Vec<systemprompt::governance::authz::UserGovernanceDecisionRow>,
        systemprompt::traits::RepositoryError,
    > {
        systemprompt::governance::authz::list_user_governance_decisions(
            &self.pool,
            user_id,
            session_id.map(systemprompt::identifiers::SessionId::as_str),
            before,
            limit,
        )
        .await
    }

    pub async fn listener(&self) -> Result<sqlx::postgres::PgListener, sqlx::Error> {
        sqlx::postgres::PgListener::connect_with(&self.pool).await
    }
}
