//! Scheduled job records surfaced on the governance pages.
use systemprompt::identifiers::JobName;

use chrono::{DateTime, Utc};

use crate::repositories::{JobsRepository, RepoError};
use crate::types::JobSummary;

impl JobsRepository {
    pub async fn list_jobs(&self) -> Result<Vec<JobSummary>, RepoError> {
        Ok(self
            .core
            .jobs
            .list_jobs()
            .await?
            .into_iter()
            .map(|j| JobSummary {
                id: j.id,
                job_name: j.job_name,
                schedule: j.schedule,
                enabled: j.enabled,
                last_run: j.last_run,
                next_run: j.next_run,
                last_status: j.last_status,
                last_error: j.last_error,
                run_count: j.run_count,
                created_at: j.created_at,
                updated_at: j.updated_at,
            })
            .collect())
    }

    pub async fn find_job_run(&self, job_name: &str) -> Result<Option<JobRunSummary>, RepoError> {
        Ok(self
            .core
            .jobs
            .find_job(&JobName::new(job_name))
            .await?
            .map(|j| JobRunSummary {
                last_run: j.last_run,
                next_run: j.next_run,
                last_status: j.last_status,
                last_error: j.last_error,
                last_message: j.last_message,
            }))
    }
}

/// One scheduled job's last run as `scheduled_jobs` records it, with the
/// message a successful run left behind (the retention job reports
/// `table=deleted` pairs there).
#[derive(Debug, Clone)]
pub struct JobRunSummary {
    pub last_run: Option<DateTime<Utc>>,
    pub next_run: Option<DateTime<Utc>>,
    pub last_status: Option<String>,
    pub last_error: Option<String>,
    pub last_message: Option<String>,
}
