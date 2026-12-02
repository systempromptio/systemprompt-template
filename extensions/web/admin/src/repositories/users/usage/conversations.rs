//! The profile pane's conversation rollup: how many conversations a user had
//! in the trailing window, split by model, plus the most recent few.
//!
//! Split out of `usage` because it is the one part of that module answering a
//! different question — not "what did this account spend" but "what did it
//! talk about". Every count here reads `conversation_requests`, so probes and
//! utility calls are counted as side calls rather than as conversations, and
//! the legacy sentinel context is already excluded by the view.

use std::collections::HashMap;

use chrono::{Duration, Utc};
use systemprompt::ai::repository::{AiRequestDimension, AiRequestFilter};
use systemprompt::identifiers::{ContextId, UserId};

use super::{
    ALL_GROUPS, CONVERSATION_WINDOW_DAYS, ConversationGroup, ConversationSummary,
    RecentConversation, user_filter,
};
use crate::repositories::{RepoError, UsersRepository};

const RECENT_LIMIT: i64 = 10;

impl UsersRepository {
    // Why: `ai_requests` has no agent column today; the existing analytics surface
    // reads agent ids from `plugin_usage_events`, which is keyed differently.
    pub async fn get_conversation_summary(
        &self,
        user_id: &UserId,
    ) -> Result<ConversationSummary, RepoError> {
        let totals = self.get_conversation_totals(user_id).await?;
        let by_model = self.list_conversation_by_model(user_id).await?;
        let recent = self.list_recent_conversations(user_id).await?;

        Ok(ConversationSummary {
            window_days: CONVERSATION_WINDOW_DAYS,
            total_conversations: totals.conversations,
            total_ai_requests: totals.ai_requests,
            side_call_count: totals.side_calls,
            by_model,
            by_agent: Vec::new(),
            latest: recent.first().cloned(),
            recent,
        })
    }

    async fn get_conversation_totals(&self, user_id: &UserId) -> Result<Totals, RepoError> {
        let row = sqlx::query!(
            r#"SELECT
            COUNT(DISTINCT context_id) FILTER (WHERE effective_kind = 'turn')::bigint AS "conversations!",
            COUNT(*) FILTER (WHERE effective_kind <> 'turn')::bigint AS "side_calls!"
          FROM conversation_requests
          WHERE user_id = $1
            AND created_at >= NOW() - make_interval(days => $2)"#,
            user_id.as_str(),
            CONVERSATION_WINDOW_DAYS,
        )
        .fetch_one(&self.pool)
        .await?;
        // Why: the request count is core's, sentinel context included; the view
        // drops the sentinel, which is right for conversations and side calls
        // but would under-report what the account actually sent.
        let ai_requests = self
            .core
            .requests
            .totals(&AiRequestFilter {
                since: Some(Utc::now() - Duration::days(i64::from(CONVERSATION_WINDOW_DAYS))),
                ..user_filter(user_id)
            })
            .await?
            .requests;
        Ok(Totals {
            conversations: row.conversations,
            ai_requests,
            side_calls: row.side_calls,
        })
    }

    async fn list_conversation_by_model(
        &self,
        user_id: &UserId,
    ) -> Result<Vec<ConversationGroup>, RepoError> {
        Ok(sqlx::query!(
            r#"SELECT
            COALESCE(model, 'unrouted') AS "model!",
            COUNT(DISTINCT context_id)::bigint AS "conversations!",
            COUNT(*)::bigint AS "ai_requests!"
          FROM conversation_requests
          WHERE user_id = $1
            AND effective_kind = 'turn'
            AND created_at >= NOW() - make_interval(days => $2)
          GROUP BY COALESCE(model, 'unrouted')
          ORDER BY COUNT(*) DESC
          LIMIT 5"#,
            user_id.as_str(),
            CONVERSATION_WINDOW_DAYS,
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| ConversationGroup {
            name: r.model,
            conversations: r.conversations,
            ai_requests: r.ai_requests,
        })
        .collect())
    }

    async fn list_recent_conversations(
        &self,
        user_id: &UserId,
    ) -> Result<Vec<RecentConversation>, RepoError> {
        let contexts: Vec<String> = self
            .core
            .requests
            .aggregate(
                &user_filter(user_id),
                Some(AiRequestDimension::Context),
                None,
                ALL_GROUPS,
            )
            .await?
            .into_iter()
            .map(|c| c.key)
            .collect();
        let rows = sqlx::query!(
            r#"SELECT
            r.context_id            AS "context_id!: ContextId",
            conversation_title(r.context_id, r.client_session_id) AS "title!",
            r.last_at               AS "last_at!",
            (r.turn_count + r.side_call_count)::bigint AS "ai_requests!",
            r.turn_count            AS "turn_count!",
            r.side_call_count       AS "side_call_count!",
            r.total_cost_microdollars AS "cost_microdollars!",
            r.model                 AS "model?"
          FROM conversation_metrics_for($1::TEXT[]) r
          WHERE r.user_id = $2
            AND r.turn_count > 0
            AND r.last_at >= NOW() - make_interval(days => $3)
          ORDER BY r.last_at DESC
          LIMIT $4"#,
            &contexts,
            user_id.as_str(),
            CONVERSATION_WINDOW_DAYS,
            RECENT_LIMIT,
        )
        .fetch_all(&self.pool)
        .await?;
        let ids: Vec<ContextId> = rows.iter().map(|r| r.context_id.clone()).collect();
        let names: HashMap<ContextId, String> = self
            .core
            .contexts
            .owned_names(user_id, &ids)
            .await?
            .into_iter()
            .collect();
        Ok(rows
            .into_iter()
            .map(|r| RecentConversation {
                context_name: names.get(&r.context_id).cloned(),
                context_id: r.context_id,
                title: r.title,
                last_activity: r.last_at,
                ai_requests: r.ai_requests,
                turn_count: r.turn_count,
                side_call_count: r.side_call_count,
                cost_microdollars: r.cost_microdollars,
                model: r.model,
                agent_name: None,
            })
            .collect())
    }
}

struct Totals {
    conversations: i64,
    ai_requests: i64,
    side_calls: i64,
}
