//! Prefix matches for the global header search bar.
//!
//! Every list page renders ids through `short_id` (twelve characters and an
//! ellipsis), so what an operator copies is a prefix, never the whole id.
//! [`list_id_matches`] asks core's decision and AI request ledgers for the
//! references that start with that prefix, newest first, so the box can offer
//! them as completions and jump straight to a unique hit.

use chrono::{DateTime, Utc};

use super::resolve::{ResolvedId, ResolvedKind};
use crate::repositories::{GovernanceRepository, RepoError};

// Why: short of this a prefix is a single hex character matching every row in
// the table; the box asks for nothing shorter.
pub const MIN_PREFIX_LEN: usize = 4;

impl GovernanceRepository {
    pub async fn list_id_matches(
        &self,
        prefix: &str,
        limit: i64,
    ) -> Result<Vec<ResolvedId>, RepoError> {
        if prefix.chars().count() < MIN_PREFIX_LEN {
            return Ok(Vec::new());
        }
        let mut rows: Vec<(ResolvedKind, String, Option<DateTime<Utc>>)> = self
            .core
            .decisions
            .suggest_references(prefix, limit)
            .await?
            .into_iter()
            .map(|s| {
                let kind = if s.is_trace {
                    ResolvedKind::Trace
                } else {
                    ResolvedKind::Session
                };
                (kind, s.reference, s.last_at)
            })
            .collect();
        #[cfg(feature = "gateway")]
        {
            use systemprompt::ai::repository::AiRequestReferenceKind;
            rows.extend(
                self.core
                    .requests
                    .suggest_references(prefix, limit)
                    .await?
                    .into_iter()
                    .map(|s| {
                        let kind = match s.kind {
                            AiRequestReferenceKind::Request => ResolvedKind::Request,
                            AiRequestReferenceKind::Trace => ResolvedKind::Trace,
                            AiRequestReferenceKind::Session => ResolvedKind::Session,
                            AiRequestReferenceKind::Context => ResolvedKind::Context,
                        };
                        (kind, s.reference, s.last_at)
                    }),
            );
        }
        #[cfg(feature = "agents")]
        rows.extend(self.agent_matches(prefix, limit).await?);
        rows.sort_by_key(|m| std::cmp::Reverse(m.2));
        rows.truncate(usize::try_from(limit).unwrap_or(0));
        let mut seen = std::collections::HashSet::new();
        Ok(rows
            .into_iter()
            .filter(|(kind, id, _)| seen.insert((*kind, id.clone())))
            .map(|(kind, id, _)| ResolvedId { kind, id })
            .collect())
    }

    // Why: core exposes no prefix search over `user_contexts`, so a context
    // or session that never reached an AI request is matched here.
    #[cfg(feature = "agents")]
    async fn agent_matches(
        &self,
        prefix: &str,
        limit: i64,
    ) -> Result<Vec<(ResolvedKind, String, Option<DateTime<Utc>>)>, RepoError> {
        let pattern = format!(
            "{}%",
            prefix
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        );
        let rows = sqlx::query!(
            r#"SELECT kind AS "kind!", id AS "id!", created_at
           FROM (
               SELECT 'session' AS kind, session_id AS id, MAX(created_at) AS created_at
               FROM user_contexts WHERE session_id LIKE $1 GROUP BY session_id
               UNION ALL
               SELECT 'context', context_id, MAX(created_at) FROM user_contexts
               WHERE context_id LIKE $1 GROUP BY context_id
           ) t
           WHERE id IS NOT NULL
           ORDER BY created_at DESC
           LIMIT $2"#,
            pattern,
            limit,
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|r| {
                let kind = if r.kind == "context" {
                    ResolvedKind::Context
                } else {
                    ResolvedKind::Session
                };
                (kind, r.id, r.created_at)
            })
            .collect())
    }
}
