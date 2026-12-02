//! ID kind resolution for the global header search bar.
//!
//! Determines whether an opaque id refers to a request, trace, session, or
//! context, and returns the canonical id for the matching detail page.

use crate::repositories::GovernanceRepository;
use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ResolvedKind {
    Request,
    Trace,
    Session,
    Context,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResolvedId {
    pub kind: ResolvedKind,
    pub id: String,
}

impl GovernanceRepository {
    pub async fn resolve_id(&self, id: &str) -> Result<Option<ResolvedId>, sqlx::Error> {
        #[cfg(feature = "gateway")]
        {
            if let Some(r) = self.lookup_request_by_id(id).await? {
                return Ok(Some(r));
            }
            if let Some(r) = self.lookup_request_by_governance_id(id).await? {
                return Ok(Some(r));
            }
        }
        #[cfg(feature = "gateway")]
        if let Some(r) = self.lookup_trace_in_ai_requests(id).await? {
            return Ok(Some(r));
        }
        if let Some(r) = self.lookup_trace_in_governance(id).await? {
            return Ok(Some(r));
        }
        #[cfg(feature = "agents")]
        if let Some(r) = self.lookup_context_in_user_contexts(id).await? {
            return Ok(Some(r));
        }
        #[cfg(feature = "gateway")]
        {
            if let Some(r) = self.lookup_context_in_ai_requests(id).await? {
                return Ok(Some(r));
            }
            if let Some(r) = self.lookup_session_in_ai_requests(id).await? {
                return Ok(Some(r));
            }
        }
        if let Some(r) = self.lookup_session_in_governance(id).await? {
            return Ok(Some(r));
        }
        #[cfg(feature = "agents")]
        if let Some(r) = self.lookup_session_in_user_contexts(id).await? {
            return Ok(Some(r));
        }
        Ok(None)
    }

    #[cfg(feature = "gateway")]
    async fn lookup_request_by_id(&self, id: &str) -> Result<Option<ResolvedId>, sqlx::Error> {
        let row = sqlx::query!(
            r#"SELECT id AS "id!" FROM ai_requests
           WHERE id = $1 OR request_id = $1 LIMIT 1"#,
            id,
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| ResolvedId {
            kind: ResolvedKind::Request,
            id: r.id,
        }))
    }

    #[cfg(feature = "gateway")]
    async fn lookup_request_by_governance_id(
        &self,
        id: &str,
    ) -> Result<Option<ResolvedId>, sqlx::Error> {
        let row = sqlx::query!(
            r#"SELECT ar.id AS "ar_id!"
           FROM governance_decisions g
           JOIN ai_requests ar ON ar.session_id = g.session_id
           WHERE g.id = $1
           ORDER BY ar.created_at ASC
           LIMIT 1"#,
            id,
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| ResolvedId {
            kind: ResolvedKind::Request,
            id: r.ar_id,
        }))
    }

    #[cfg(feature = "gateway")]
    async fn lookup_trace_in_ai_requests(
        &self,
        id: &str,
    ) -> Result<Option<ResolvedId>, sqlx::Error> {
        let row = sqlx::query!(
            r#"SELECT trace_id AS "trace_id!" FROM ai_requests
           WHERE trace_id = $1 LIMIT 1"#,
            id,
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| ResolvedId {
            kind: ResolvedKind::Trace,
            id: r.trace_id,
        }))
    }

    // Why: an enforcement site with no AI request still writes a governance row,
    // and since core 0.34.0 its trace id lives in `governance_decisions` alone.
    async fn lookup_trace_in_governance(
        &self,
        id: &str,
    ) -> Result<Option<ResolvedId>, sqlx::Error> {
        let row = sqlx::query!(
            r#"SELECT trace_id AS "trace_id!" FROM governance_decisions
           WHERE trace_id = $1 LIMIT 1"#,
            id,
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| ResolvedId {
            kind: ResolvedKind::Trace,
            id: r.trace_id,
        }))
    }

    #[cfg(feature = "agents")]
    async fn lookup_context_in_user_contexts(
        &self,
        id: &str,
    ) -> Result<Option<ResolvedId>, sqlx::Error> {
        let row = sqlx::query!(
            r#"SELECT context_id AS "context_id!" FROM user_contexts
           WHERE context_id = $1 LIMIT 1"#,
            id,
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| ResolvedId {
            kind: ResolvedKind::Context,
            id: r.context_id,
        }))
    }

    #[cfg(feature = "gateway")]
    async fn lookup_context_in_ai_requests(
        &self,
        id: &str,
    ) -> Result<Option<ResolvedId>, sqlx::Error> {
        let row = sqlx::query!(
            r#"SELECT context_id AS "context_id!" FROM ai_requests
           WHERE context_id = $1 LIMIT 1"#,
            id,
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| ResolvedId {
            kind: ResolvedKind::Context,
            id: r.context_id,
        }))
    }

    #[cfg(feature = "gateway")]
    async fn lookup_session_in_ai_requests(
        &self,
        id: &str,
    ) -> Result<Option<ResolvedId>, sqlx::Error> {
        let row = sqlx::query!(
            r#"SELECT session_id AS "session_id!" FROM ai_requests
           WHERE session_id = $1 LIMIT 1"#,
            id,
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| ResolvedId {
            kind: ResolvedKind::Session,
            id: r.session_id,
        }))
    }

    async fn lookup_session_in_governance(
        &self,
        id: &str,
    ) -> Result<Option<ResolvedId>, sqlx::Error> {
        let row = sqlx::query!(
            r#"SELECT session_id AS "session_id!" FROM governance_decisions
           WHERE session_id = $1 LIMIT 1"#,
            id,
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| ResolvedId {
            kind: ResolvedKind::Session,
            id: r.session_id,
        }))
    }

    #[cfg(feature = "agents")]
    async fn lookup_session_in_user_contexts(
        &self,
        id: &str,
    ) -> Result<Option<ResolvedId>, sqlx::Error> {
        let row = sqlx::query!(
            r#"SELECT session_id AS "session_id!" FROM user_contexts
           WHERE session_id = $1 LIMIT 1"#,
            id,
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| ResolvedId {
            kind: ResolvedKind::Session,
            id: r.session_id,
        }))
    }
}
