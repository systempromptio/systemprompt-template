//! The header counts for the access-control page.
//!
//! Three totals an auditor reads before the ledger: how many groups, projects
//! and people the rules below can name. Each read degrades to zero rather
//! than taking the page down; the ledger is the reason the page was opened.


use crate::error::AdminResult;
use crate::repositories::scope::SubjectScope;

use super::view::AcStatsView;
use crate::repositories::AdminRepositories;

pub(super) async fn load_stats(repos: &AdminRepositories) -> AdminResult<AcStatsView> {
    let (users, groups, projects) = tokio::join!(
        repos.users.list_users(&SubjectScope::All),
        repos.groups.list_groups(),
        repos.projects.list_project_summaries(),
    );
    Ok(AcStatsView {
        users: users.map(|v| v.len())?,
        groups: groups.map(|v| v.len())?,
        projects: projects.map(|v| v.len())?,
    })
}
