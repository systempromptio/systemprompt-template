//! The `analysis_reports` queue: a request from the console, a fenced lease
//! for the job, completion with the model's findings, and retry. Every
//! statement is bound; the job never interpolates.

use chrono::{DateTime, Utc};
use sqlx::types::Json;

use systemprompt::identifiers::AiRequestId;

use super::{ReportDigestInputs, ReportFindings};
use crate::repositories::{AnalysisRepository, RepoError};

/// One request as the console makes it.
#[derive(Debug, Clone)]
pub struct NewReport {
    pub scope_kind: String,
    pub scope_id: Option<String>,
    pub scope_label: Option<String>,
    pub window_start: DateTime<Utc>,
    pub window_end: DateTime<Utc>,
    pub requested_by: String,
    pub inputs: ReportDigestInputs,
    // Why: the generation task holds this lease from the insert, so the one
    // completion path (`update_report_completion`) stays fenced.
    pub lease_token: String,
}

/// What the job writes back after the one model call.
#[derive(Debug)]
pub struct ReportCompletion<'a> {
    pub id: &'a str,
    pub lease_token: &'a str,
    pub findings: &'a ReportFindings,
    pub provider: &'a str,
    pub model: &'a str,
    pub ai_request_id: Option<&'a str>,
    pub input_tokens: Option<i32>,
    pub output_tokens: Option<i32>,
}

impl AnalysisRepository {
    pub async fn insert_report_request(&self, report: NewReport) -> Result<String, sqlx::Error> {
        let id = uuid::Uuid::new_v4().to_string();
        sqlx::query!(
        r#"INSERT INTO analysis_reports
               (id, scope_kind, scope_id, scope_label, window_start, window_end, requested_by, inputs,
                lease_token, lease_until, attempts)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, clock_timestamp() + interval '10 minutes', 1)"#,
        id,
        report.scope_kind,
        report.scope_id,
        report.scope_label,
        report.window_start,
        report.window_end,
        report.requested_by,
        Json(report.inputs) as _,
        report.lease_token
    )
    .execute(&self.pool)
    .await?;
        Ok(id)
    }

    // Why: the call's cost is settled by the gateway after the response returns,
    // so it is read from core's request log here; a later run may re-read it.
    pub async fn update_report_completion(
        &self,
        done: ReportCompletion<'_>,
    ) -> Result<bool, RepoError> {
        let cost = match done.ai_request_id {
            Some(id) => self
                .core
                .ai_requests
                .get_by_id(&AiRequestId::new(id))
                .await?
                .map(|r| r.accounting.cost_microdollars),
            None => None,
        };
        let result = sqlx::query!(
            r#"UPDATE analysis_reports
           SET status = 'generated', findings = $3, provider = $4, model = $5, ai_request_id = $6,
               input_tokens = $7, output_tokens = $8,
               cost_microdollars = $9,
               generated_at = clock_timestamp(), lease_token = NULL, lease_until = NULL,
               last_error = NULL, updated_at = clock_timestamp()
           WHERE id = $1 AND lease_token = $2"#,
            done.id,
            done.lease_token,
            Json(done.findings) as _,
            done.provider,
            done.model,
            done.ai_request_id,
            done.input_tokens,
            done.output_tokens,
            cost
        )
        .execute(&self.pool)
        .await?;
        Ok(result.rows_affected() > 0)
    }

    // Why: a report is written once, in the moment it was asked for; a failure
    // is recorded with its reason and the page offers Retry, which is a fresh
    // request rather than a hidden retry loop.
    pub async fn fail_report(
        &self,
        id: &str,
        lease_token: &str,
        error: &str,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"UPDATE analysis_reports
           SET status = 'failed', lease_token = NULL, lease_until = NULL,
               last_error = LEFT($3, 500), updated_at = clock_timestamp()
           WHERE id = $1 AND lease_token = $2"#,
            id,
            lease_token,
            error
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
