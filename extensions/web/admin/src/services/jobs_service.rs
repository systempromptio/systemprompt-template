//! Scheduled job listing for the admin handlers.


use crate::error::AdminResult;
use crate::repositories::AdminRepositories;
use crate::types::JobSummary;

pub(crate) async fn list_jobs(repos: &AdminRepositories) -> AdminResult<Vec<JobSummary>> {
    let jobs = repos.jobs.list_jobs().await?;
    Ok(jobs)
}
