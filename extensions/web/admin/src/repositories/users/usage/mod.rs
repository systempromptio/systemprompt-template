//! Per-user usage aggregations over core's AI request ledger for the profile
//! pane.
//!
//! Every token count is core's `total_tokens` (the stored `tokens_used`, the
//! one canonical billable total), so this pane and the dashboard agree;
//! `tests/integration/admin-core/src/usage_reconciliation.rs` asserts it.

use crate::repositories::{RepoError, UsersRepository};
use chrono::{DateTime, Duration, Utc};
use serde::Serialize;
use systemprompt::ai::repository::{AiRequestDimension, AiRequestFilter};
use systemprompt::identifiers::{ContextId, UserId};

pub(super) fn user_filter(user_id: &UserId) -> AiRequestFilter {
    AiRequestFilter {
        user_ids: Some(vec![user_id.clone()]),
        ..AiRequestFilter::default()
    }
}

const ALL_GROUPS: i64 = 100_000;

#[cfg(feature = "agents")]
mod conversations;

#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct UsageWindow {
    pub requests: i64,
    pub tokens: i64,
    pub cost_microdollars: i64,
    pub previous_cost_microdollars: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ModelShare {
    pub model: String,
    pub requests: i64,
    pub tokens: i64,
    pub cost_microdollars: i64,
    pub token_share: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConversationGroup {
    pub name: String,
    pub conversations: i64,
    pub ai_requests: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecentConversation {
    pub context_id: ContextId,
    pub context_name: Option<String>,
    pub title: String,
    pub last_activity: DateTime<Utc>,
    // Why: every request in the conversation, side calls included; `turn_count`
    // is the number the pane leads with.
    pub ai_requests: i64,
    pub turn_count: i64,
    pub side_call_count: i64,
    pub cost_microdollars: i64,
    pub model: Option<String>,
    pub agent_name: Option<String>,
}

// Why: the trailing window every conversation rollup on the profile pane is
// Why: computed over. Carried on the summary so the template can label the
// Why: figures with the window they were actually measured across — the label
// Why: used to read "all time" over a 30-day count.
pub const CONVERSATION_WINDOW_DAYS: i32 = 30;

#[derive(Debug, Clone, Serialize)]
pub struct ConversationSummary {
    pub window_days: i32,
    // Why: conversations with at least one turn; probes and utility calls are
    // counted apart in `side_call_count`. `total_ai_requests` alone is every
    // request of every kind.
    pub total_conversations: i64,
    pub total_ai_requests: i64,
    pub side_call_count: i64,
    pub by_model: Vec<ConversationGroup>,
    pub by_agent: Vec<ConversationGroup>,
    pub latest: Option<RecentConversation>,
    pub recent: Vec<RecentConversation>,
}

impl Default for ConversationSummary {
    fn default() -> Self {
        Self {
            window_days: CONVERSATION_WINDOW_DAYS,
            total_conversations: 0,
            total_ai_requests: 0,
            side_call_count: 0,
            by_model: Vec::new(),
            by_agent: Vec::new(),
            latest: None,
            recent: Vec::new(),
        }
    }
}

/// Lifetime gateway rollup for one user, backing the admin user-detail page.
/// Unwindowed on purpose: an admin opening a user's page is asking what that
/// account has ever done, not what it did this month.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct UserGatewayUsage {
    pub requests: i64,
    pub conversations: i64,
    pub failed: i64,
    pub tokens: i64,
    pub cost_microdollars: i64,
    pub first_request_at: Option<DateTime<Utc>>,
    pub last_request_at: Option<DateTime<Utc>>,
}

impl UsersRepository {
    // Why: `window_days` is the trailing window; `previous` covers the equivalent
    // prior window so the caller can compute a delta.
    pub async fn get_usage_window(
        &self,
        user_id: &UserId,
        window_days: i32,
    ) -> Result<UsageWindow, RepoError> {
        let now = Utc::now();
        let window = Duration::days(i64::from(window_days));
        let curr = self
            .core
            .requests
            .totals(&AiRequestFilter {
                since: Some(now - window),
                ..user_filter(user_id)
            })
            .await?;
        let prev = self
            .core
            .requests
            .totals(&AiRequestFilter {
                since: Some(now - window - window),
                until: Some(now - window),
                ..user_filter(user_id)
            })
            .await?;
        Ok(UsageWindow {
            requests: curr.requests,
            tokens: curr.total_tokens,
            cost_microdollars: curr.cost_microdollars,
            previous_cost_microdollars: Some(prev.cost_microdollars),
        })
    }

    // Why: `window_days: None` is the lifetime view the admin user-detail page
    // wants; `Some(n)` is the trailing window the profile pane reports.
    pub async fn list_top_models(
        &self,
        user_id: &UserId,
        window_days: Option<i32>,
        limit: i64,
    ) -> Result<Vec<ModelShare>, RepoError> {
        let filter = AiRequestFilter {
            since: window_days.map(|d| Utc::now() - Duration::days(i64::from(d))),
            ..user_filter(user_id)
        };
        let total = self.core.requests.totals(&filter).await?.total_tokens;
        let mut rows = self
            .core
            .requests
            .aggregate(&filter, Some(AiRequestDimension::Model), None, ALL_GROUPS)
            .await?;
        rows.sort_by_key(|r| std::cmp::Reverse(r.total_tokens));
        rows.truncate(usize::try_from(limit).unwrap_or(0));
        let share = |tokens: i64| {
            if total > 0 {
                tokens as f64 / total as f64
            } else {
                0.0
            }
        };
        Ok(rows
            .into_iter()
            .map(|r| ModelShare {
                token_share: share(r.total_tokens),
                model: r.key,
                requests: r.requests,
                tokens: r.total_tokens,
                cost_microdollars: r.cost_microdollars,
            })
            .collect())
    }

    // Why: the admin user-detail page needs a lifetime rollup, not the profile
    // pane's trailing window. The legacy sentinel is left out of the
    // conversation count only: its requests are real traffic and still belong
    // in the request, token, and cost totals.
    pub async fn get_ai_request_summary(
        &self,
        user_id: &UserId,
    ) -> Result<UserGatewayUsage, RepoError> {
        let filter = user_filter(user_id);
        let totals = self.core.requests.totals(&filter).await?;
        let legacy = ContextId::legacy_context_row();
        let conversations = self
            .core
            .requests
            .aggregate(&filter, Some(AiRequestDimension::Context), None, ALL_GROUPS)
            .await?
            .iter()
            .filter(|c| c.key != legacy.as_str())
            .count();
        let failed = self
            .core
            .requests
            .aggregate(&filter, Some(AiRequestDimension::Status), None, ALL_GROUPS)
            .await?
            .into_iter()
            .find(|s| s.key == "failed")
            .map_or(0, |s| s.requests);
        Ok(UserGatewayUsage {
            requests: totals.requests,
            conversations: i64::try_from(conversations).unwrap_or(i64::MAX),
            failed,
            tokens: totals.total_tokens,
            cost_microdollars: totals.cost_microdollars,
            first_request_at: totals.first_at,
            last_request_at: totals.last_at,
        })
    }
}
