//! Identifier resolution to a `session_id`.

use systemprompt::governance::authz::DecisionFilter;
use systemprompt::identifiers::{GovernanceDecisionId, SessionId};

use crate::repositories::{GovernanceRepository, RepoError};

impl GovernanceRepository {
    pub(super) async fn resolve_session_id(
        &self,
        id: &str,
    ) -> Result<Option<SessionId>, RepoError> {
        if let Some(decision) = self
            .core
            .decisions
            .find(&GovernanceDecisionId::new(id))
            .await?
        {
            return Ok(Some(decision.session_id));
        }

        #[cfg(feature = "gateway")]
        if let Some(sid) = self
            .core
            .requests
            .resolve_reference(id)
            .await?
            .and_then(|r| r.session_id)
        {
            return Ok(Some(sid));
        }

        if let Some(row) = sqlx::query!(
            r#"SELECT session_id as "session_id!: SessionId" FROM plugin_usage_events WHERE session_id = $1 LIMIT 1"#,
            id,
        )
        .fetch_optional(&self.pool)
        .await?
        {
            return Ok(Some(row.session_id));
        }

        // Why: the hook spine is empty for gateway-only runs, so a session that
        // has decisions but no plugin events must still resolve.
        let in_session = DecisionFilter {
            session_ids: Some(vec![SessionId::new(id)]),
            ..DecisionFilter::default()
        };
        if !id.is_empty() && self.core.decisions.totals(&in_session).await?.total > 0 {
            return Ok(Some(SessionId::new(id)));
        }
        Ok(None)
    }
}
