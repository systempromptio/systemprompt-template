//! What the judge's own calls cost: read back from core's AI request ledger
//! once the gateway has settled them.

use chrono::Utc;
use systemprompt::ai::repository::AiRequestFilter;
use systemprompt::identifiers::{ActorKindTag, AiRequestId};

use super::repository::ConversationJudgeRepository;
use crate::jobs::JobError;
use crate::repositories::RepoError;

impl ConversationJudgeRepository {
    pub(super) async fn request_cost(&self, id: Option<&str>) -> Result<Option<i64>, JobError> {
        let Some(id) = id else { return Ok(None) };
        Ok(self
            .ai_requests
            .get_by_id(&AiRequestId::new(id))
            .await
            .map_err(RepoError::from)?
            .map(|r| r.accounting.cost_microdollars))
    }

    // Why: settlement lands after the verdict row is written; this catches up
    // the judge's own spend so the page can show what the label cost.
    pub(super) async fn update_judge_costs(&self) -> Result<u64, JobError> {
        let pending = sqlx::query!(
            r#"SELECT context_id AS "context_id!", ai_request_id AS "ai_request_id!", cost_microdollars
                 FROM conversation_analyses
                WHERE ai_request_id IS NOT NULL AND classified_at >= now() - interval '1 day'"#
        )
        .fetch_all(&self.pool)
        .await?;
        let mut updated = 0;
        for row in pending {
            let cost = self.request_cost(Some(&row.ai_request_id)).await?;
            if cost.is_some() && cost != row.cost_microdollars {
                updated += sqlx::query!(
                    "UPDATE conversation_analyses SET cost_microdollars = $2 WHERE context_id = $1",
                    row.context_id,
                    cost
                )
                .execute(&self.pool)
                .await?
                .rows_affected();
            }
        }
        Ok(updated)
    }

    // Why: what this job has spent on judge calls since UTC midnight.
    pub(super) async fn get_job_spend_today(&self, job_name: &str) -> Result<i64, JobError> {
        let midnight = Utc::now()
            .date_naive()
            .and_hms_opt(0, 0, 0)
            .map(|t| t.and_utc());
        let filter = AiRequestFilter {
            since: midnight,
            actor_kind: Some(ActorKindTag::Job),
            actor_id: Some(job_name.to_owned()),
            ..AiRequestFilter::default()
        };
        Ok(self
            .requests
            .totals(&filter)
            .await
            .map_err(RepoError::from)?
            .cost_microdollars)
    }
}
