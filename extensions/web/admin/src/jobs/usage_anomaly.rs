//! `usage_anomaly` job: hourly spike detection over gateway traffic, persisted
//! and alerted.
//!
//! Compares the last complete hour's requests, cost, and errors against the
//! trailing week's hourly average. A metric past its multiplier *and* its
//! absolute floor is an anomaly: the floor keeps a quiet instance from
//! alerting on 3 requests where there were 1, the multiplier keeps a busy one
//! from alerting on ordinary growth. Findings persist to `usage_anomalies` —
//! unlike core's in-memory anomaly service, a restart cannot forget an
//! incident — and the primary key makes the first detection per window the
//! only one that alerts.

use sqlx::PgPool;
use systemprompt::database::DbPool;
use systemprompt::traits::{Job, JobContext, JobResult};

use crate::jobs::error::JobError;

// Why: observed must exceed baseline * multiplier AND the absolute floor.
// Errors get the tighter multiplier because an error spike is an incident at
// far lower volume than a traffic spike is.
const REQUESTS_MULTIPLIER: i64 = 3;
const COST_MULTIPLIER: i64 = 3;
const ERRORS_MULTIPLIER: i64 = 5;
const REQUESTS_FLOOR: i64 = 50;
const COST_FLOOR_MICRODOLLARS: i64 = 1_000_000;
const ERRORS_FLOOR: i64 = 10;

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct UsageAnomalyJob;

struct HourlyObservation {
    window_start: chrono::DateTime<chrono::Utc>,
    requests: i64,
    cost_microdollars: i64,
    errors: i64,
    baseline_requests: i64,
    baseline_cost: i64,
    baseline_errors: i64,
}

impl UsageAnomalyJob {
    pub(crate) async fn execute_with_pool(pool: &PgPool) -> Result<JobResult, JobError> {
        let start = std::time::Instant::now();
        let obs = load_hourly_observation(pool).await?;
        let findings = [
            evaluate(
                "requests",
                obs.requests,
                obs.baseline_requests,
                REQUESTS_MULTIPLIER,
                REQUESTS_FLOOR,
            ),
            evaluate(
                "cost",
                obs.cost_microdollars,
                obs.baseline_cost,
                COST_MULTIPLIER,
                COST_FLOOR_MICRODOLLARS,
            ),
            evaluate(
                "errors",
                obs.errors,
                obs.baseline_errors,
                ERRORS_MULTIPLIER,
                ERRORS_FLOOR,
            ),
        ];
        let mut recorded = 0u64;
        for finding in findings.into_iter().flatten() {
            if record_anomaly(pool, &obs, finding).await? {
                recorded += 1;
                alert(finding, &obs);
            }
        }
        let duration_ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
        tracing::info!(
            anomalies = recorded,
            duration_ms,
            "Usage anomaly sweep completed"
        );
        Ok(JobResult::success()
            .with_stats(recorded, 0)
            .with_duration(duration_ms))
    }
}

/// A metric past its threshold. Public for the unit tests behind `internals`.
#[derive(Debug, Clone, Copy)]
pub struct Finding {
    pub metric: &'static str,
    pub observed: i64,
    pub baseline: i64,
}

pub fn evaluate(
    metric: &'static str,
    observed: i64,
    baseline: i64,
    multiplier: i64,
    floor: i64,
) -> Option<Finding> {
    let threshold = baseline.saturating_mul(multiplier).max(floor);
    (observed >= threshold && observed >= floor).then_some(Finding {
        metric,
        observed,
        baseline,
    })
}

// Why: the baseline divides the trailing week by its 168 hours rather than
// averaging only same-hour windows — simpler, and a spike big enough to matter
// clears a whole-week average with the multipliers above.
async fn load_hourly_observation(pool: &PgPool) -> Result<HourlyObservation, JobError> {
    use chrono::{Duration, DurationRound, Utc};
    use systemprompt::ai::repository::{AiRequestAnalyticsRepository, AiRequestFilter};
    let requests = AiRequestAnalyticsRepository::new(&std::sync::Arc::new(
        systemprompt::database::Database::from_pools(std::sync::Arc::new(pool.clone()), None),
    ));
    let hour = Utc::now()
        .duration_trunc(Duration::hours(1))
        .map_err(JobError::internal)?;
    let window_start = hour - Duration::hours(1);
    let window = |since, until| AiRequestFilter {
        since: Some(since),
        until: Some(until),
        production_only: true,
        ..AiRequestFilter::default()
    };
    let current = requests
        .totals(&window(window_start, hour))
        .await
        .map_err(crate::repositories::RepoError::from)?;
    let baseline = requests
        .totals(&window(hour - Duration::hours(169), window_start))
        .await
        .map_err(crate::repositories::RepoError::from)?;
    Ok(HourlyObservation {
        window_start,
        requests: current.requests,
        cost_microdollars: current.cost_microdollars,
        errors: current.errors,
        baseline_requests: baseline.requests / 168,
        baseline_cost: baseline.cost_microdollars / 168,
        baseline_errors: baseline.errors / 168,
    })
}

// Why: `xmax = 0` reports the INSERT arm, so a re-run over the same hour never
// re-alerts — same transition-not-state contract as the budget warnings.
async fn record_anomaly(
    pool: &PgPool,
    obs: &HourlyObservation,
    finding: Finding,
) -> Result<bool, JobError> {
    let row = sqlx::query!(
        r#"INSERT INTO usage_anomalies (metric, window_start, observed, baseline)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (metric, window_start) DO UPDATE SET
            observed = EXCLUDED.observed,
            baseline = EXCLUDED.baseline
         RETURNING (xmax = 0) AS "first_detection!""#,
        finding.metric,
        obs.window_start,
        finding.observed,
        finding.baseline,
    )
    .fetch_one(pool)
    .await?;
    Ok(row.first_detection)
}

fn alert(finding: Finding, obs: &HourlyObservation) {
    let (observed, baseline) = if finding.metric == "cost" {
        (usd(finding.observed), usd(finding.baseline))
    } else {
        (finding.observed.to_string(), finding.baseline.to_string())
    };
    // Why: the Slack delivery this used to fan out to is gone with the rest of
    // the Slack integration. The finding still has to leave a trace a human can
    // find, so it warns on the transition — the first-detection rule above
    // keeps a recurring condition from warning on every observation.
    tracing::warn!(
        metric = %finding.metric,
        window_start = %obs.window_start.format("%Y-%m-%d %H:%M UTC"),
        %observed,
        %baseline,
        "usage anomaly: check /admin/analytics?tab=spend and the request log"
    );
}

fn usd(microdollars: i64) -> String {
    format!("${:.2}", crate::numeric::to_f64(microdollars) / 1_000_000.0)
}

#[async_trait::async_trait]
impl Job for UsageAnomalyJob {
    fn name(&self) -> &'static str {
        "usage_anomaly"
    }

    fn tags(&self) -> Vec<&'static str> {
        vec![systemprompt_web_shared::JOB_TAG]
    }

    fn description(&self) -> &'static str {
        "Hourly spike detection over gateway requests/cost/errors, persisted and Slack-alerted"
    }

    // Why: five past the hour, so the hour being judged is complete and the
    // rollup-heavy top-of-hour jobs have the lock to themselves.
    fn schedule(&self) -> &'static str {
        "0 5 * * * *"
    }

    async fn execute(
        &self,
        ctx: &JobContext,
    ) -> Result<JobResult, systemprompt::traits::ProviderError> {
        tracing::info!(actor = %ctx.actor().user_id.as_str(), "Usage anomaly sweep invoked");

        let db = ctx.get::<DbPool>()?;
        let pool = db.write_pool();

        Ok(Self::execute_with_pool(&pool).await?)
    }
}
