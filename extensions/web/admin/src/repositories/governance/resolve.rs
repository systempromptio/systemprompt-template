//! ID kind resolution for the global header search bar.
//!
//! Determines whether an opaque id refers to a request, trace, session, or
//! context, and returns the canonical id for the matching detail page. Core's
//! AI request and decision ledgers answer first; a context or session that
//! only exists in `user_contexts` is read from that table directly.

use serde::Serialize;
use systemprompt::governance::authz::DecisionFilter;
use systemprompt::identifiers::{SessionId, TraceId};

use crate::repositories::{GovernanceRepository, RepoError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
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

const fn resolved(kind: ResolvedKind, id: String) -> ResolvedId {
    ResolvedId { kind, id }
}

impl GovernanceRepository {
    pub async fn resolve_id(&self, id: &str) -> Result<Option<ResolvedId>, RepoError> {
        #[cfg(feature = "gateway")]
        let reference = {
            use systemprompt::ai::repository::AiRequestReferenceKind as Kind;
            let reference = self.core.requests.resolve_reference(id).await?;
            if let Some(r) = reference.as_ref().filter(|r| r.kind == Kind::Request) {
                return Ok(Some(resolved(ResolvedKind::Request, r.id.to_string())));
            }
            if let Some(request) = self.first_request_of_decision(id).await? {
                return Ok(Some(resolved(ResolvedKind::Request, request)));
            }
            if reference.as_ref().is_some_and(|r| r.kind == Kind::Trace) {
                return Ok(Some(resolved(ResolvedKind::Trace, id.to_owned())));
            }
            reference
        };
        let decisions = &self.core.decisions;
        let traced = DecisionFilter {
            trace_id: Some(TraceId::new(id)),
            ..DecisionFilter::default()
        };
        if decisions.totals(&traced).await?.total > 0 {
            return Ok(Some(resolved(ResolvedKind::Trace, id.to_owned())));
        }
        #[cfg(feature = "agents")]
        if let Ok(context) = systemprompt::identifiers::ContextId::try_new(id)
            && !self
                .core
                .contexts
                .list_records(&[context])
                .await?
                .is_empty()
        {
            return Ok(Some(resolved(ResolvedKind::Context, id.to_owned())));
        }
        #[cfg(feature = "gateway")]
        {
            use systemprompt::ai::repository::AiRequestReferenceKind as Kind;
            match reference.map(|r| r.kind) {
                Some(Kind::Context) => {
                    return Ok(Some(resolved(ResolvedKind::Context, id.to_owned())));
                },
                Some(Kind::Session) => {
                    return Ok(Some(resolved(ResolvedKind::Session, id.to_owned())));
                },
                _ => {},
            }
        }
        let in_session = DecisionFilter {
            session_ids: Some(vec![SessionId::new(id)]),
            ..DecisionFilter::default()
        };
        if decisions.totals(&in_session).await?.total > 0 {
            return Ok(Some(resolved(ResolvedKind::Session, id.to_owned())));
        }
        #[cfg(feature = "agents")]
        if self
            .core
            .contexts
            .find_by_session_id(&SessionId::new(id))
            .await?
            .is_some()
        {
            return Ok(Some(resolved(ResolvedKind::Session, id.to_owned())));
        }
        Ok(None)
    }

    // Why: a governance decision id resolves to the first AI request of its
    // session — the request that opened the call the decision governed.
    #[cfg(feature = "gateway")]
    async fn first_request_of_decision(&self, id: &str) -> Result<Option<String>, RepoError> {
        use systemprompt::ai::repository::AiRequestFilter;
        use systemprompt::identifiers::GovernanceDecisionId;
        let Some(decision) = self
            .core
            .decisions
            .find(&GovernanceDecisionId::new(id))
            .await?
        else {
            return Ok(None);
        };
        let filter = AiRequestFilter {
            session_id: Some(decision.session_id),
            ..AiRequestFilter::default()
        };
        let requests = &self.core.requests;
        let count = requests.totals(&filter).await?.requests;
        if count == 0 {
            return Ok(None);
        }
        Ok(requests
            .list(&filter, 1, count - 1)
            .await?
            .pop()
            .map(|r| r.id.to_string()))
    }
}
