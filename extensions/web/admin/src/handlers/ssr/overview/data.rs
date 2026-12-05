//! Loading the overview's widgets.
//!
//! Every widget keeps its own `Result` all the way to the view, which renders
//! the failed ones as a notice in place and draws the rest. The landing page
//! is where an operator finds out something is wrong; a page that blanks
//! because one aggregate could not be read is the one failure mode it must not
//! have.

use std::sync::Arc;


#[cfg(feature = "gateway")]
use crate::repositories::analytics::site::SiteScope;
#[cfg(feature = "gateway")]
use crate::repositories::analytics::site::models::ModelStatsRow;
#[cfg(feature = "gateway")]
use crate::repositories::overview::kpis::OverviewKpis;
#[cfg(feature = "gateway")]
use crate::repositories::overview::queues::UsageAnomalyRow;
#[cfg(feature = "gateway")]
use crate::repositories::overview::scopes::ScopeCostRow;
#[cfg(feature = "gateway")]
use crate::repositories::scope::{ScopeKind, SubjectScope};

#[cfg(feature = "gateway")]
use super::view::OverviewRange;
use crate::repositories::AdminRepositories;

// Why: how many containers each leaderboard carries. Five is what fits beside
// the other board without either one scrolling.
#[cfg(feature = "gateway")]
pub(super) const TOP_SCOPES: i64 = 5;

// Why: how many models the usage board lists before pointing at the Models
// tab that owns the full table.
#[cfg(feature = "gateway")]
pub(super) const TOP_MODELS: usize = 5;

// Why: how many open anomalies the page lists before pointing at the page that
// owns them.
#[cfg(feature = "gateway")]
const TOP_ANOMALIES: i64 = 5;

#[cfg(feature = "gateway")]
pub(super) type Loaded<T> = Result<T, sqlx::Error>;

pub(super) struct OverviewData {
    pub pending_approvals: Result<i64, crate::repositories::RepoError>,
    #[cfg(feature = "gateway")]
    pub usage: OverviewUsageData,
}

// Why: the widgets the gateway member's request log supplies.
#[cfg(feature = "gateway")]
pub(super) struct OverviewUsageData {
    pub kpis: Result<OverviewKpis, crate::repositories::RepoError>,
    pub buckets: Result<Vec<i64>, crate::repositories::RepoError>,
    pub anomalies: Loaded<Vec<UsageAnomalyRow>>,
    pub projects: Result<Vec<ScopeCostRow>, crate::repositories::RepoError>,
    pub groups: Result<Vec<ScopeCostRow>, crate::repositories::RepoError>,
    pub models: Result<Vec<ModelStatsRow>, crate::repositories::RepoError>,
}

#[cfg(feature = "gateway")]
pub(super) async fn load_overview(
    repos: &Arc<AdminRepositories>,
    range: OverviewRange,
) -> OverviewData {
    let (pending_approvals, usage) = tokio::join!(
        repos.overview.count_pending_approvals(),
        load_usage(repos, range),
    );
    OverviewData {
        pending_approvals,
        usage,
    }
}

#[cfg(not(feature = "gateway"))]
pub(super) async fn load_overview(repos: &Arc<AdminRepositories>) -> OverviewData {
    OverviewData {
        pending_approvals: repos.overview.count_pending_approvals().await,
    }
}

#[cfg(feature = "gateway")]
async fn load_usage(repos: &Arc<AdminRepositories>, range: OverviewRange) -> OverviewUsageData {
    let window = range.time_range();
    // Why: the overview is instance-wide, so the model board reads the same
    // unscoped window every tile above it reads.
    let scope = SiteScope::new(SubjectScope::All);
    let (kpis, buckets, anomalies, projects, groups, models) = tokio::join!(
        repos.overview.get_overview_kpis(window),
        repos.overview.list_request_buckets(window),
        repos.overview.list_open_anomalies(TOP_ANOMALIES),
        repos
            .overview
            .list_top_scopes_by_cost(ScopeKind::Project, window, TOP_SCOPES),
        repos
            .overview
            .list_top_scopes_by_cost(ScopeKind::Group, window, TOP_SCOPES),
        repos.analytics.list_model_stats(window, &scope),
    );
    OverviewUsageData {
        kpis,
        buckets,
        anomalies,
        projects,
        groups,
        models,
    }
}
