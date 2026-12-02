//! Top-level chain assembly: resolve the id, fan out the per-table fetches, and
//! roll the parts up into a single [`ChainEnvelope`].


#[cfg(feature = "gateway")]
use super::{AiRequestSummary, RequestTotals};
use super::{ChainEnvelope, ChainIdentity, ChainTotals};
use crate::repositories::GovernanceRepository;

#[cfg(feature = "gateway")]
fn request_totals(requests: &[AiRequestSummary]) -> RequestTotals {
    let mut totals = RequestTotals {
        request_count: requests.len() as i64,
        ..RequestTotals::default()
    };
    for r in requests {
        totals.total_cost_microdollars += r.cost_microdollars;
        totals.total_input_tokens += i64::from(r.input_tokens.unwrap_or(0));
        totals.total_output_tokens += i64::from(r.output_tokens.unwrap_or(0));
    }
    totals
}

impl GovernanceRepository {
    // Why: `id` may be a `decision_id`, `request_id`, `trace_id`, or `session_id`.
    // An id that resolves to no session yields `Ok(None)`; only a query failure is
    // an `Err`.
    pub async fn find_decision_chain(
        &self,
        id: &str,
    ) -> Result<Option<ChainEnvelope>, sqlx::Error> {
        let Some(session_id) = self.resolve_session_id(id).await? else {
            return Ok(None);
        };

        let (decisions, slots) = self.list_chain_decisions(&session_id).await?;
        #[cfg(feature = "gateway")]
        let (requests, request_trace_id) = self.list_requests(&session_id).await?;
        let events = self.list_events(&session_id).await?;
        let transcript = self.find_transcript(&session_id).await?;
        let summary = self.find_summary(&session_id).await?;

        let identity = ChainIdentity {
            user_id: slots.user_id,
            agent_id: slots.agent_id,
            agent_scope: slots.agent_scope,
        };

        let totals = ChainTotals {
            decisions: decisions.len() as i64,
            denials: decisions.iter().filter(|d| d.decision == "deny").count() as i64,
            events: events.len() as i64,
            #[cfg(feature = "gateway")]
            requests: request_totals(&requests),
        };
        #[cfg(feature = "gateway")]
        let trace_id = request_trace_id;
        #[cfg(not(feature = "gateway"))]
        let trace_id = None;

        Ok(Some(ChainEnvelope {
            trace_id,
            session_id,
            identity,
            decisions,
            #[cfg(feature = "gateway")]
            requests,
            events,
            transcript,
            summary,
            totals,
        }))
    }
}
