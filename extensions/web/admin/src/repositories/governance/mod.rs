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

use systemprompt::governance::authz::DecisionFilter as CoreDecisionFilter;

use crate::repositories::scope::SubjectScope;
use crate::util::time_range::TimeRange;

// Why: every group of a window; core caps an aggregate at its limit.
pub(crate) const ALL_GROUPS: i64 = 100_000;

pub(crate) fn window_filter(range: TimeRange, scope: &SubjectScope) -> CoreDecisionFilter {
    CoreDecisionFilter {
        since: Some(range.from),
        until: Some(range.to),
        user_ids: scope.user_ids(),
        ..CoreDecisionFilter::default()
    }
}

pub mod approvals;
pub mod chain;
pub mod decision_calls;
pub mod decision_log;
mod decision_stats;
pub mod filter_options;
#[cfg(feature = "gateway")]
pub mod findings;
pub mod hook_events;
pub mod rankings;
pub mod resolve;
pub mod secret_audit_log;
pub mod suggest;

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
}
