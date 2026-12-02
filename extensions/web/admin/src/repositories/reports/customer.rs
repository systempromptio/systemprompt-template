//! A project's month, as its people are allowed to see it.
//!
//! Nothing here carries `cost_microdollars`. What we paid a provider is an
//! internal figure, and a report that carries it is one screenshot away from
//! becoming a pricing discussion. Dropping the figure at the repository —
//! rather than in the template — means the guarantee survives someone adding a
//! field to the view-model later.
//!
//! The scope is a [`SubjectScope`]: every user, or the id list the caller may
//! see. A user in no project folds into `unassigned` rather than dropping out
//! of the totals.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use systemprompt::ai::repository::{AiRequestAggregate, AiRequestDimension, AiRequestFilter};
use systemprompt::identifiers::UserId;

use crate::error::AdminError;
use crate::repositories::scope::SubjectScope;
use crate::repositories::{RepoError, ReportsRepository};

/// The header figures: who was active and what they used.
#[derive(Debug, Clone, Copy)]
pub struct CustomerMonthSummary {
    // Why: Users that actually made a request in the month.
    pub active_users: i64,
    pub requests: i64,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub cache_read_tokens: i64,
    // Why: reasoning tokens are billed inside `output_tokens`, so this is a
    // share of that column, never an addition to it.
    pub reasoning_tokens: i64,
    // Why: `tokens_used` as written by `CanonicalUsage::billable_total()` --
    // the one definition of a request's billable total. Summing the component
    // columns here would double-count the cached slice.
    pub total_tokens: i64,
    pub error_count: i64,
}

impl ReportsRepository {
    async fn month_by_user(
        &self,
        scope: &SubjectScope,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Result<Vec<AiRequestAggregate>, RepoError> {
        let filter = AiRequestFilter {
            since: Some(from),
            until: Some(to),
            user_ids: scope.user_ids(),
            production_only: true,
            ..AiRequestFilter::default()
        };
        Ok(self
            .core
            .requests
            .aggregate(&filter, Some(AiRequestDimension::User), None, 100_000)
            .await?)
    }

    async fn projects_of(
        &self,
        users: &[String],
    ) -> Result<HashMap<String, Vec<String>>, RepoError> {
        Ok(sqlx::query!(
            r#"SELECT user_id, ARRAY_AGG(DISTINCT project_id ORDER BY project_id) AS "projects!"
             FROM project_members WHERE user_id = ANY($1) GROUP BY user_id"#,
            users
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| (r.user_id, r.projects))
        .collect())
    }

    // Why: Users with no activity are omitted: their row would be a line of
    // zeroes, and on a busy month that is most of the table.
    pub async fn list_customer_month_users(
        &self,
        scope: &SubjectScope,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Result<Vec<CustomerUserUsage>, AdminError> {
        let groups = self.month_by_user(scope, from, to).await?;
        let keys: Vec<String> = groups.iter().map(|g| g.key.clone()).collect();
        let ids: Vec<UserId> = keys.iter().map(UserId::new).collect();
        let users = self.core.users_by_id(&ids).await?;
        let projects = self.projects_of(&keys).await?;
        let mut rows: Vec<CustomerUserUsage> = groups
            .into_iter()
            .filter_map(|g| {
                let user = users.get(&UserId::new(&g.key))?;
                Some(CustomerUserUsage {
                    email: user.email.clone(),
                    display_name: user
                        .display_name
                        .clone()
                        .filter(|d| !d.is_empty())
                        .unwrap_or_else(|| user.name.clone()),
                    project: projects.get(&g.key).map(|p| p.join(", ")),
                    requests: g.requests,
                    input_tokens: g.input_tokens,
                    output_tokens: g.output_tokens,
                    reasoning_tokens: g.reasoning_tokens,
                    total_tokens: g.total_tokens,
                    distinct_models: g.distinct_models,
                })
            })
            .collect();
        rows.sort_by(|a, b| {
            b.total_tokens
                .cmp(&a.total_tokens)
                .then(b.requests.cmp(&a.requests))
        });
        Ok(rows)
    }

    pub async fn list_customer_month_projects(
        &self,
        scope: &SubjectScope,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Result<Vec<CustomerProjectUsage>, AdminError> {
        let groups = self.month_by_user(scope, from, to).await?;
        let keys: Vec<String> = groups.iter().map(|g| g.key.clone()).collect();
        let projects = self.projects_of(&keys).await?;
        let unassigned = vec!["unassigned".to_owned()];
        let mut by_project: HashMap<String, CustomerProjectUsage> = HashMap::new();
        for g in &groups {
            for project in projects.get(&g.key).unwrap_or(&unassigned) {
                let row =
                    by_project
                        .entry(project.clone())
                        .or_insert_with(|| CustomerProjectUsage {
                            project: project.clone(),
                            members: 0,
                            requests: 0,
                            input_tokens: 0,
                            output_tokens: 0,
                            reasoning_tokens: 0,
                            total_tokens: 0,
                        });
                row.members += 1;
                row.requests += g.requests;
                row.input_tokens += g.input_tokens;
                row.output_tokens += g.output_tokens;
                row.reasoning_tokens += g.reasoning_tokens;
                row.total_tokens += g.total_tokens;
            }
        }
        let mut rows: Vec<CustomerProjectUsage> = by_project.into_values().collect();
        rows.sort_by(|a, b| {
            b.total_tokens
                .cmp(&a.total_tokens)
                .then(a.project.cmp(&b.project))
        });
        Ok(rows)
    }

    pub async fn list_customer_month_models(
        &self,
        scope: &SubjectScope,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Result<Vec<CustomerModelUsage>, AdminError> {
        let filter = AiRequestFilter {
            since: Some(from),
            until: Some(to),
            user_ids: scope.user_ids(),
            production_only: true,
            ..AiRequestFilter::default()
        };
        let mut rows: Vec<CustomerModelUsage> = self
            .core
            .requests
            .aggregate(
                &filter,
                Some(AiRequestDimension::Provider),
                Some(AiRequestDimension::Model),
                100_000,
            )
            .await?
            .into_iter()
            .map(|g| CustomerModelUsage {
                provider: g.key,
                model: g.sub_key,
                requests: g.requests,
                input_tokens: g.input_tokens,
                output_tokens: g.output_tokens,
                cache_read_tokens: g.cache_read_tokens,
                reasoning_tokens: g.reasoning_tokens,
                total_tokens: g.total_tokens,
            })
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.total_tokens));
        Ok(rows)
    }
}

/// One user's consumption for the month.
#[derive(Debug, Clone)]
pub struct CustomerUserUsage {
    pub email: String,
    pub display_name: String,
    pub project: Option<String>,
    pub requests: i64,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub reasoning_tokens: i64,
    pub total_tokens: i64,
    pub distinct_models: i64,
}

/// One project's consumption for the month.
#[derive(Debug, Clone)]
pub struct CustomerProjectUsage {
    pub project: String,
    pub members: i64,
    pub requests: i64,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub reasoning_tokens: i64,
    pub total_tokens: i64,
}

/// One model's consumption for the month.
#[derive(Debug, Clone)]
pub struct CustomerModelUsage {
    pub provider: String,
    pub model: String,
    pub requests: i64,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub cache_read_tokens: i64,
    pub reasoning_tokens: i64,
    pub total_tokens: i64,
}
