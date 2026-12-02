//! The operator's provider cost for one calendar month.
//!
//! By supplier and by model, plus the daily series behind the chart. Every
//! figure is microdollars, the unit every price in the system is already
//! accounted in.

use chrono::{DateTime, Utc};
use systemprompt::ai::repository::{AiRequestDimension, AiRequestFilter};

use crate::error::AdminError;
use crate::repositories::ReportsRepository;

/// What we owe one upstream, or spent on one model, for the month.
#[derive(Debug, Clone)]
pub struct SupplierMonthCost {
    pub key: String,
    pub requests: i64,
    pub tokens: i64,
    pub cost_microdollars: i64,
}

impl ReportsRepository {
    // Why: Rejected requests never reached an upstream and carry no provider or
    // model, so they are excluded rather than grouped as blank.
    async fn month_costs(
        &self,
        by: AiRequestDimension,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Result<Vec<SupplierMonthCost>, AdminError> {
        let filter = AiRequestFilter {
            since: Some(from),
            until: Some(to),
            ..AiRequestFilter::default()
        };
        let mut rows: Vec<SupplierMonthCost> = self
            .core
            .requests
            .aggregate(&filter, Some(by), None, 100_000)
            .await?
            .into_iter()
            .filter(|g| g.key != "unrouted")
            .map(|g| SupplierMonthCost {
                key: g.key,
                requests: g.requests,
                tokens: g.input_tokens + g.output_tokens,
                cost_microdollars: g.cost_microdollars,
            })
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.cost_microdollars));
        Ok(rows)
    }

    pub async fn list_provider_month_costs(
        &self,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Result<Vec<SupplierMonthCost>, AdminError> {
        self.month_costs(AiRequestDimension::Provider, from, to)
            .await
    }

    pub async fn list_model_month_costs(
        &self,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Result<Vec<SupplierMonthCost>, AdminError> {
        let mut rows = self
            .month_costs(AiRequestDimension::Model, from, to)
            .await?;
        rows.truncate(20);
        Ok(rows)
    }
}
