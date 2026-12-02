//! The paged safety-finding log from core's safety-finding ledger.
//!
//! The second enforcement plane. Unlike the governance chain these findings run
//! in both directions, so `phase` is the direction — a request-phase finding
//! read what the caller sent, a response-phase one read what the model said.
//!
//! A finding carries no identity of its own; core's reads join the request
//! it hangs off for the caller, which is also what makes the rows scopeable.

use chrono::{DateTime, Utc};
use systemprompt::identifiers::{SessionId, UserId};

use systemprompt::ai::repository::{SafetyFindingFilter, SafetyFindingRow};

use crate::repositories::scope::SubjectScope;
use crate::repositories::{GovernanceRepository, RepoError};
use crate::util::time_range::TimeRange;

/// One scanner finding, as the safety tab renders it.
#[derive(Debug, Clone)]
pub struct SafetyFindingLogRow {
    pub id: String,
    pub created_at: DateTime<Utc>,
    pub category: String,
    pub scanner: String,
    pub severity: String,
    pub phase: String,
    pub blocked: bool,
    pub excerpt: Option<String>,
    pub ai_request_id: String,
    pub user_id: Option<UserId>,
    pub model: Option<String>,
    pub trace_id: Option<String>,
    pub session_id: Option<SessionId>,
}

/// The safety KPIs: what was scanned, and what that scan actually refused.
#[derive(Debug, Clone, Copy, Default)]
pub struct SafetyStats {
    pub findings: i64,
    pub blocked: i64,
    pub audited: i64,
    pub categories: i64,
    pub inbound: i64,
    pub outbound: i64,
}

/// What the toolbar narrowed the findings to.
#[derive(Debug, Clone, Default)]
pub struct FindingFilter {
    pub category: Option<String>,
    pub blocked: Option<bool>,
    pub search: Option<String>,
}

fn core_filter(
    range: TimeRange,
    scope: &SubjectScope,
    filter: &FindingFilter,
) -> SafetyFindingFilter {
    SafetyFindingFilter {
        since: range.from,
        until: range.to,
        user_ids: scope.user_ids(),
        category: filter.category.clone(),
        blocked: filter.blocked,
        search: filter.search.clone(),
    }
}

impl From<SafetyFindingRow> for SafetyFindingLogRow {
    fn from(f: SafetyFindingRow) -> Self {
        Self {
            id: f.id.to_string(),
            created_at: f.created_at,
            category: f.category,
            scanner: f.scanner,
            severity: f.severity,
            phase: f.phase,
            blocked: f.blocked,
            excerpt: f.excerpt,
            ai_request_id: f.ai_request_id.to_string(),
            user_id: f.user_id,
            model: f.model,
            trace_id: f.trace_id.map(|t| t.to_string()),
            session_id: f.session_id,
        }
    }
}

impl GovernanceRepository {
    pub async fn list_safety_findings_paged(
        &self,
        range: TimeRange,
        scope: &SubjectScope,
        filter: &FindingFilter,
        slice: super::PageSlice,
    ) -> Result<(Vec<SafetyFindingLogRow>, i64), RepoError> {
        let filter = core_filter(range, scope, filter);
        let rows = self
            .core
            .safety
            .list_filtered(&filter, slice.limit, slice.offset)
            .await?;
        let total = self.core.safety.summarize(&filter).await?.findings;
        Ok((
            rows.into_iter().map(SafetyFindingLogRow::from).collect(),
            total,
        ))
    }

    // Why: `findings` and `blocked` are deliberately separate measures. Under warn
    // mode a finding in a blocking category is recorded and the call proceeds, so a
    // non-zero findings count beside a zero blocked count is the signal that the
    // plane is absorbing rather than enforcing.
    pub async fn get_safety_stats(
        &self,
        range: TimeRange,
        scope: &SubjectScope,
    ) -> Result<SafetyStats, RepoError> {
        let s = self
            .core
            .safety
            .summarize(&core_filter(range, scope, &FindingFilter::default()))
            .await?;
        Ok(SafetyStats {
            findings: s.findings,
            blocked: s.blocked,
            audited: s.audited,
            categories: s.categories,
            inbound: s.inbound,
            outbound: s.outbound,
        })
    }

    // Why: the select is built from what the window actually holds, not from a
    // fixed list — a category nobody tripped is not an option worth offering.
    pub async fn list_finding_categories(
        &self,
        range: TimeRange,
        scope: &SubjectScope,
    ) -> Result<Vec<String>, RepoError> {
        Ok(self
            .core
            .safety
            .list_categories(&core_filter(range, scope, &FindingFilter::default()))
            .await?)
    }
}
