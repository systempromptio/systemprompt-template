//! Discovery: which conversations the judge queues, and the operator's
//! re-queue switch. A conversation qualifies once it has a turn, has been
//! quiet for the configured window, and either was never classified or grew
//! past the fingerprint its last verdict recorded. A session the harness
//! reported closed (`SessionEnd`) is queued at once instead of after the quiet
//! window.

use std::collections::HashMap;

use chrono::{DateTime, Duration, Utc};
use systemprompt::ai::repository::{AiRequestAggregate, AiRequestDimension, AiRequestFilter};
use systemprompt::identifiers::{ActorKindTag, ContextId, UserId};

use super::repository::ConversationJudgeRepository;
use crate::jobs::JobError;
use crate::repositories::RepoError;

// Why: every conversation in the lookback; core caps an aggregate at its limit.
const ALL_GROUPS: i64 = 100_000;

#[derive(Debug, Default)]
struct Latest {
    requests: i64,
    turns: i64,
    last_at: Option<DateTime<Utc>>,
    user_at: Option<DateTime<Utc>>,
    user_id: Option<UserId>,
}

// Why: the sentinel context core pools context-less requests under; never a
// conversation.
const LEGACY_CONTEXT: &str = "00000000-0000-0000-0000-4c4547414359";

#[derive(Debug, Clone, Copy)]
pub(super) struct DiscoveryWindow {
    pub(super) quiet_minutes: i32,
    pub(super) lookback_days: i32,
}

impl ConversationJudgeRepository {
    // Why: when the harness last reported each context's session closed
    // (`SessionEnd`), keyed by context.
    async fn session_ends(
        &self,
        sessions: &[AiRequestAggregate],
    ) -> Result<HashMap<String, DateTime<Utc>>, JobError> {
        let client_sessions: Vec<String> = sessions
            .iter()
            .filter(|g| !g.sub_key.is_empty())
            .map(|g| g.sub_key.clone())
            .collect();
        let ended: HashMap<String, DateTime<Utc>> = sqlx::query!(
            r#"SELECT session_id, MAX(created_at) AS "ended_at!" FROM plugin_usage_events
             WHERE event_type = 'SessionEnd' AND session_id = ANY($1) GROUP BY session_id"#,
            &client_sessions
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| (r.session_id, r.ended_at))
        .collect();
        let mut closed: HashMap<String, DateTime<Utc>> = HashMap::new();
        for g in sessions {
            if let Some(at) = ended.get(&g.sub_key) {
                let slot = closed.entry(g.key.clone()).or_insert(*at);
                *slot = (*slot).max(*at);
            }
        }
        Ok(closed)
    }

    // Why: queues every quiet conversation with at least one turn that has
    // never been classified, and re-queues classified ones that grew since.
    // Returns how many rows were inserted or flipped back to pending.
    #[expect(
        clippy::too_many_lines,
        reason = "one fold of three request aggregates into the queue insert"
    )]
    pub(super) async fn discover_and_enqueue(
        &self,
        window: DiscoveryWindow,
    ) -> Result<u64, JobError> {
        let now = Utc::now();
        let filter = AiRequestFilter {
            since: Some(now - Duration::days(i64::from(window.lookback_days))),
            production_only: true,
            exclude_actor_kind: Some(ActorKindTag::Job),
            ..AiRequestFilter::default()
        };
        let by_context = |then| {
            self.requests.aggregate(
                &filter,
                Some(AiRequestDimension::Context),
                Some(then),
                ALL_GROUPS,
            )
        };
        let (kinds, users, sessions) = tokio::try_join!(
            by_context(AiRequestDimension::RequestKind),
            by_context(AiRequestDimension::User),
            by_context(AiRequestDimension::ClientSession),
        )
        .map_err(RepoError::from)?;
        let mut latest: HashMap<String, Latest> = HashMap::new();
        for g in kinds.into_iter().filter(|g| g.key != LEGACY_CONTEXT) {
            let entry = latest.entry(g.key).or_default();
            entry.requests += g.requests;
            entry.last_at = entry.last_at.max(g.last_at);
            if g.sub_key == "turn" {
                entry.turns += g.requests;
            }
        }
        for g in users {
            if let Some(entry) = latest.get_mut(&g.key)
                && g.last_at >= entry.user_at
            {
                entry.user_at = g.last_at;
                entry.user_id = Some(UserId::new(g.sub_key));
            }
        }
        let closed = self.session_ends(&sessions).await?;
        let quiet_before = now - Duration::minutes(i64::from(window.quiet_minutes));
        let mut context_ids = Vec::new();
        let mut user_ids = Vec::new();
        let mut request_counts = Vec::new();
        for (context, l) in &latest {
            let (Some(last_at), Some(user)) = (l.last_at, &l.user_id) else {
                continue;
            };
            let session_ended = closed.get(context).is_some_and(|at| *at >= last_at);
            if l.turns >= 1 && (last_at < quiet_before || session_ended) {
                context_ids.push(context.clone());
                user_ids.push(user.to_string());
                request_counts.push(l.requests);
            }
        }
        let result = sqlx::query!(
            r#"
            WITH quiet AS (
                SELECT * FROM UNNEST($1::text[], $2::text[], $3::bigint[])
                    AS q(context_id, user_id, request_count)
            )
            INSERT INTO conversation_analyses (context_id, user_id, status)
            SELECT q.context_id, q.user_id, 'pending' FROM quiet q
            ON CONFLICT (context_id) DO UPDATE
                SET status = 'pending', attempts = 0, next_attempt = clock_timestamp(),
                    user_id = EXCLUDED.user_id, updated_at = clock_timestamp()
                WHERE conversation_analyses.status = 'classified'
                  AND conversation_analyses.lease_until IS NULL
                  AND (SELECT q.request_count FROM quiet q WHERE q.context_id = conversation_analyses.context_id)
                      > conversation_analyses.source_request_count
            "#,
            &context_ids,
            &user_ids,
            &request_counts,
        )
        .execute(&self.pool)
        .await?;
        Ok(result.rows_affected())
    }

    // Why: forces one conversation back onto the queue regardless of state.
    pub(super) async fn mark_for_rejudging(
        &self,
        context_id: &ContextId,
    ) -> Result<bool, JobError> {
        let user_id = self
            .requests
            .list(&Self::context_filter(context_id), 1, 0)
            .await
            .map_err(RepoError::from)?
            .into_iter()
            .next()
            .map(|r| r.user_id.to_string());
        let Some(user_id) = user_id else {
            return Ok(false);
        };
        sqlx::query!(
            r#"INSERT INTO conversation_analyses (context_id, user_id, status)
               VALUES ($1, $2, 'pending')
               ON CONFLICT (context_id) DO UPDATE
                   SET status = 'pending', attempts = 0, next_attempt = clock_timestamp(),
                       lease_token = NULL, lease_until = NULL, updated_at = clock_timestamp()"#,
            context_id.as_str(),
            user_id
        )
        .execute(&self.pool)
        .await?;
        Ok(true)
    }
}
