//! Resolving a trace or session id to the session the waterfall is keyed on.

use systemprompt::ai::repository::AiRequestReferenceKind;
use systemprompt::governance::authz::DecisionFilter;
use systemprompt::identifiers::{SessionId, TraceId};

use crate::repositories::{RepoError, TracesRepository};

impl TracesRepository {
    pub async fn resolve_trace_session(&self, id: &str) -> Result<Option<SessionId>, RepoError> {
        let reference = self.core.requests.resolve_reference(id).await?;
        if let Some(session) = reference
            .as_ref()
            .filter(|r| r.kind == AiRequestReferenceKind::Trace)
            .and_then(|r| r.session_id.clone())
        {
            return Ok(Some(session));
        }

        // Why: a decision refused before routing records its trace only on the
        // decision; without this arm the decision log links it and the detail page
        // answers 404.
        let decisions = &self.core.decisions;
        let traced = DecisionFilter {
            trace_id: Some(TraceId::new(id)),
            ..DecisionFilter::default()
        };
        if let Some(row) = decisions.list(&traced, 1, 0).await?.pop() {
            return Ok(Some(row.session_id));
        }

        let in_session = DecisionFilter {
            session_ids: Some(vec![SessionId::new(id)]),
            ..DecisionFilter::default()
        };
        if decisions.totals(&in_session).await?.total > 0
            || reference.is_some_and(|r| r.kind == AiRequestReferenceKind::Session)
        {
            return Ok(Some(SessionId::new(id)));
        }

        // Why: hook-only traces exist solely in plugin_usage_events; without this
        // arm the trace list links them but the detail page answers 404.
        Ok(sqlx::query_scalar!(
            r#"SELECT session_id AS "session_id!: SessionId"
           FROM plugin_usage_events
           WHERE session_id = $1
           LIMIT 1"#,
            id,
        )
        .fetch_optional(&self.pool)
        .await?)
    }
}
