//! Read side of the site analytics dashboard (`/admin/analytics`).
//!
//! Every read here takes the same [`SiteScope`]: every user, or the resolved
//! user id list. Evaluation gateway traffic is excluded everywhere
//! (`production_only`): demo traffic is not a business metric.

use systemprompt::identifiers::UserId;

use crate::repositories::AdminRepositories;
use crate::repositories::scope::{Attribution, Scope, SubjectScope};

pub mod anomalies;
pub mod code;
pub mod cost;
pub mod distribution;
pub mod kpis;
pub mod latency;
pub mod leaderboards;
pub mod model_series;
pub mod models;
pub mod series;
pub mod session_costs;
pub mod sessions;
#[cfg(feature = "mcp")]
pub mod skills;
#[cfg(feature = "mcp")]
pub mod tools;
pub mod user_rollups;

// Why: turns the scope a reader asked for into the user id list every query on
// this page binds. Named for what it builds rather than `resolve`, because the
// membership resolution one level down is already called that, and two
// same-named functions on one call path read as one operation when they are
// not. `Exclusive` is the default and the only attribution a total is ever
// reported under; a caller asking for `Member` is showing a "who uses what"
// breakdown and must label it as overlapping.
pub async fn resolve_site_scope(
    repos: &AdminRepositories,
    scope: &Scope,
    attribution: Attribution,
) -> Result<SiteScope, crate::repositories::RepoError> {
    let resolved = scope.resolve(repos, attribution).await?;
    Ok(SiteScope {
        scope: resolved,
        user_id: match scope {
            Scope::User(user_id) => Some(user_id.clone()),
            _ => None,
        },
        attribution,
    })
}

/// Drill-down filters, all conjunctive. Written out rather than derived
/// because a default would make the every-user view the one a caller
/// reaches by naming nothing.
#[derive(Debug, Clone)]
pub struct SiteScope {
    pub scope: SubjectScope,
    pub user_id: Option<UserId>,
    // Why: how a person in more than one container is counted. Every total,
    // leaderboard and cost figure on this page is `Exclusive`, so container
    // figures partition the instance and sum back to it.
    pub attribution: Attribution,
}

impl SiteScope {
    #[must_use]
    pub const fn new(scope: SubjectScope) -> Self {
        Self {
            scope,
            user_id: None,
            attribution: Attribution::Exclusive,
        }
    }

    // Why: whether the figures on screen deliberately overlap, so the page can
    // say so rather than letting a reader sum them.
    #[must_use]
    pub const fn is_member_view(&self) -> bool {
        matches!(self.attribution, Attribution::Member)
    }

    #[must_use]
    pub fn user_id_str(&self) -> Option<&str> {
        self.user_id.as_ref().map(UserId::as_str)
    }

    #[must_use]
    pub fn user_ids(&self) -> Option<Vec<UserId>> {
        match (self.scope.user_ids(), &self.user_id) {
            (Some(ids), Some(one)) => Some(ids.into_iter().filter(|id| id == one).collect()),
            (None, Some(one)) => Some(vec![one.clone()]),
            (ids, None) => ids,
        }
    }

    #[must_use]
    pub fn request_filter(
        &self,
        range: crate::util::time_range::TimeRange,
    ) -> systemprompt::ai::repository::AiRequestFilter {
        systemprompt::ai::repository::AiRequestFilter {
            since: Some(range.from),
            until: Some(range.to),
            user_ids: self.user_ids(),
            production_only: true,
            ..Default::default()
        }
    }
}
