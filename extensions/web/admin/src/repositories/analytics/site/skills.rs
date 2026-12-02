//! Skill adoption and the conversations it reached, for the analytics Skills
//! tab.
//!
//! A skill is not an execution. Invoking one pastes its instructions into the
//! conversation and costs nothing of its own; every figure here is therefore
//! either a count of invocations or a fact about the **conversations** that
//! invoked the skill. The rows read the same facts the Analysis section reads
//! — `analysis_skill_version_events`, joined to core's gateway request
//! aggregates on the client's native session id, with evaluation traffic
//! excluded — so a number here agrees with the number there.
//!
//! Per-skill conversation spend overlaps: a conversation that invoked two
//! skills is counted under both, so the rows must never be summed. The totals
//! query deduplicates conversations and requests for the honest window figure.

use std::collections::HashMap;

use systemprompt::ai::repository::{AiRequestDimension, AiRequestFilter};
use systemprompt::identifiers::UserId;

use super::SiteScope;
use crate::repositories::analytics::ALL_GROUPS;
use crate::repositories::{AnalyticsRepository, RepoError};
use crate::util::time_range::TimeRange;

#[derive(Debug, Clone)]
pub struct SkillStatsRow {
    pub skill: String,
    // Why: the managed resource this skill resolved to through a verified
    // installation receipt, when it did — the key the Analysis pages use.
    pub resource_id: Option<String>,
    pub invocations: i64,
    pub slash_invocations: i64,
    pub tool_invocations: i64,
    pub attributed_invocations: i64,
    pub distinct_users: i64,
    pub conversations: i64,
    pub requests: i64,
    pub priced_requests: i64,
    pub conversation_cost_microdollars: i64,
    pub conversation_tokens: i64,
}

#[derive(Debug, Clone, Copy, Default)]
struct Spend {
    requests: i64,
    priced_requests: i64,
    cost: i64,
    tokens: i64,
}

impl AnalyticsRepository {
    // Why: the production turns of each harness session, keyed by the client's
    // native session id; a session that spent anything counts all its turns as
    // priced, since core aggregates a session rather than listing its rows.
    async fn session_spend(&self, users: &[String]) -> Result<HashMap<String, Spend>, RepoError> {
        if users.is_empty() {
            return Ok(HashMap::new());
        }
        let filter = AiRequestFilter {
            user_ids: Some(users.iter().map(UserId::new).collect()),
            production_only: true,
            ..AiRequestFilter::default()
        };
        Ok(self
            .core
            .requests
            .aggregate(
                &filter,
                Some(AiRequestDimension::ClientSession),
                Some(AiRequestDimension::RequestKind),
                ALL_GROUPS,
            )
            .await?
            .into_iter()
            .filter(|g| !g.key.is_empty() && g.sub_key == "turn")
            .map(|g| {
                (
                    g.key,
                    Spend {
                        requests: g.requests,
                        priced_requests: if g.cost_microdollars > 0 {
                            g.requests
                        } else {
                            0
                        },
                        cost: g.cost_microdollars,
                        tokens: g.input_tokens + g.output_tokens,
                    },
                )
            })
            .collect())
    }

    pub async fn list_skill_stats(
        &self,
        range: TimeRange,
        scope: &SiteScope,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<SkillStatsRow>, i64), RepoError> {
        let rows = sqlx::query!(
            r#"SELECT e.skill AS "skill!",
                  MAX(e.resource_id) FILTER (WHERE e.attribution_status = 'verified') AS resource_id,
                  COUNT(*)::BIGINT AS "invocations!",
                  COUNT(*) FILTER (WHERE e.source = 'slash')::BIGINT AS "slash!",
                  COUNT(*) FILTER (WHERE e.source = 'tool')::BIGINT AS "tool!",
                  COUNT(*) FILTER (WHERE e.attribution_status = 'verified')::BIGINT AS "attributed!",
                  COUNT(DISTINCT e.user_id)::BIGINT AS "distinct_users!",
                  COUNT(DISTINCT e.session_id)::BIGINT AS "conversations!",
                  ARRAY_AGG(DISTINCT e.session_id) FILTER (WHERE e.session_id IS NOT NULL) AS sessions,
                  ARRAY_AGG(DISTINCT e.user_id) AS "users!",
                  COUNT(*) OVER ()::BIGINT AS "total!"
             FROM analysis_skill_version_events e
            WHERE e.invoked_at >= $1 AND e.invoked_at < $2
              AND e.skill IS NOT NULL
              AND ($3::TEXT[] IS NULL OR e.user_id = ANY($3))
              AND ($4::TEXT IS NULL OR e.user_id = $4)
            GROUP BY e.skill
            ORDER BY COUNT(*) DESC, e.skill
            LIMIT $5 OFFSET $6"#,
            range.from,
            range.to,
            scope.scope.as_sql(),
            scope.user_id_str(),
            limit,
            offset,
        )
        .fetch_all(&self.pool)
        .await?;
        let mut users: Vec<String> = rows.iter().flat_map(|r| r.users.iter().cloned()).collect();
        users.sort();
        users.dedup();
        let spend = self.session_spend(&users).await?;
        let total = rows.first().map_or(0, |r| r.total);
        Ok((
            rows.into_iter()
                .map(|r| {
                    let s = r
                        .sessions
                        .unwrap_or_default()
                        .iter()
                        .filter_map(|session| spend.get(session))
                        .fold(Spend::default(), |acc, s| Spend {
                            requests: acc.requests + s.requests,
                            priced_requests: acc.priced_requests + s.priced_requests,
                            cost: acc.cost + s.cost,
                            tokens: acc.tokens + s.tokens,
                        });
                    SkillStatsRow {
                        skill: r.skill,
                        resource_id: r.resource_id,
                        invocations: r.invocations,
                        slash_invocations: r.slash,
                        tool_invocations: r.tool,
                        attributed_invocations: r.attributed,
                        distinct_users: r.distinct_users,
                        conversations: r.conversations,
                        requests: s.requests,
                        priced_requests: s.priced_requests,
                        conversation_cost_microdollars: s.cost,
                        conversation_tokens: s.tokens,
                    }
                })
                .collect(),
            total,
        ))
    }

    pub async fn get_skill_totals(
        &self,
        range: TimeRange,
        scope: &SiteScope,
    ) -> Result<SkillTotals, RepoError> {
        let row = sqlx::query!(
            r#"SELECT COUNT(*)::BIGINT AS "invocations!",
                  COUNT(*) FILTER (WHERE e.attribution_status = 'verified')::BIGINT AS "attributed!",
                  COUNT(DISTINCT e.skill)::BIGINT AS "skills!",
                  COUNT(DISTINCT e.user_id)::BIGINT AS "users!",
                  COALESCE(ARRAY_AGG(DISTINCT e.session_id) FILTER (WHERE e.session_id IS NOT NULL),
                           ARRAY[]::TEXT[]) AS "sessions!",
                  COALESCE(ARRAY_AGG(DISTINCT e.user_id), ARRAY[]::TEXT[]) AS "user_ids!"
             FROM analysis_skill_version_events e
            WHERE e.invoked_at >= $1 AND e.invoked_at < $2
              AND e.skill IS NOT NULL
              AND ($3::TEXT[] IS NULL OR e.user_id = ANY($3))
              AND ($4::TEXT IS NULL OR e.user_id = $4)"#,
            range.from,
            range.to,
            scope.scope.as_sql(),
            scope.user_id_str(),
        )
        .fetch_one(&self.pool)
        .await?;
        let spend = self.session_spend(&row.user_ids).await?;
        let reached: Vec<&Spend> = row.sessions.iter().filter_map(|s| spend.get(s)).collect();
        Ok(SkillTotals {
            invocations: row.invocations,
            attributed_invocations: row.attributed,
            distinct_skills: row.skills,
            distinct_users: row.users,
            conversations: i64::try_from(row.sessions.len()).unwrap_or(i64::MAX),
            requests: reached.iter().map(|s| s.requests).sum(),
            conversation_cost_microdollars: reached.iter().map(|s| s.cost).sum(),
        })
    }
}

/// The window's totals across every skill, with conversations and requests
/// counted once each however many skills they touched.
#[derive(Debug, Default, Clone, Copy)]
pub struct SkillTotals {
    pub invocations: i64,
    pub attributed_invocations: i64,
    pub distinct_skills: i64,
    pub distinct_users: i64,
    pub conversations: i64,
    pub requests: i64,
    pub conversation_cost_microdollars: i64,
}
