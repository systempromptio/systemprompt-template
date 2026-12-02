//! Data access for the after-the-fact gateway-ACL detector.
//!
//! The detector re-runs the ACL resolver over recent `/v1/messages` requests
//! and records a governance decision for any that should have been denied,
//! reading and writing through core's request analytics and decision ledger.

use systemprompt::ai::repository::AiRequestFilter;
use systemprompt::governance::authz::{DecisionTag, GovernanceDecisionRecord};
use systemprompt::identifiers::{Actor, ActorKind, ContextId, SessionId, UserId};
use systemprompt::traits::RequestStatus;

use crate::repositories::{ConfigRepository, RepoError};

/// A recent request the detector re-evaluates.
#[derive(Debug)]
pub struct RecentAiRequest {
    pub id: String,
    pub user_id: UserId,
    pub session_id: Option<SessionId>,
    pub model: String,
}

/// Fields for one after-the-fact decision.
#[derive(Debug)]
pub struct GatewayAclDecision<'a> {
    pub decision_id: &'a str,
    pub user_id: &'a str,
    pub session_id: &'a str,
    pub model: &'a str,
    pub reason: &'a str,
    // JSON: governance audit payload; each policy stage writes its own shape.
    pub evaluated_rules: &'a serde_json::Value,
}

const DETECTOR: &str = "gateway_acl_detector";

impl ConfigRepository {
    pub async fn list_recent_unrejected_requests(
        &self,
        since_minutes: i64,
    ) -> Result<Vec<RecentAiRequest>, RepoError> {
        let filter = AiRequestFilter {
            since: Some(chrono::Utc::now() - chrono::Duration::minutes(since_minutes)),
            statuses: Some(vec![
                RequestStatus::Pending,
                RequestStatus::Completed,
                RequestStatus::Failed,
            ]),
            ..AiRequestFilter::default()
        };
        Ok(self
            .core
            .requests
            .list(&filter, 10_000, 0)
            .await?
            .into_iter()
            .filter_map(|r| {
                Some(RecentAiRequest {
                    model: r.model?,
                    id: r.id.to_string(),
                    user_id: r.user_id,
                    session_id: r.session_id,
                })
            })
            .collect())
    }

    // Why: the accountable party is the request's user; the actor is this
    // after-the-fact scan, recorded as the detector job rather than a person.
    pub async fn insert_gateway_acl_decision(
        &self,
        decision: GatewayAclDecision<'_>,
    ) -> Result<(), RepoError> {
        let session =
            (!decision.session_id.is_empty()).then(|| SessionId::new(decision.session_id));
        let context_id = ContextId::derived_from_session(&SessionId::new(decision.session_id));
        let actor = Actor {
            user_id: UserId::new(decision.user_id),
            kind: ActorKind::Job {
                job_name: DETECTOR.to_owned(),
            },
        };
        self.core
            .governance
            .insert(&GovernanceDecisionRecord {
                id: decision.decision_id,
                actor: &actor,
                session_id: session.as_ref(),
                tool_name: decision.model,
                agent_id: None,
                agent_scope: None,
                decision: DecisionTag::Deny,
                policy: "gateway_acl",
                reason: decision.reason,
                evaluated_rules: decision.evaluated_rules,
                plugin_id: None,
                act_chain: &[],
                context_id: &context_id,
                task_id: None,
                trace_id: None,
                client_id: None,
                tool_use_id: None,
            })
            .await?;
        Ok(())
    }
}
