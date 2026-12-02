//! The document a conversation leaves the console as, and the reads that
//! assemble it from the planes the detail pages already show separately.

use chrono::{DateTime, Utc};
use serde::Serialize;
use systemprompt::identifiers::{ContextId, SessionId, UserId};

use crate::error::{AdminError, AdminResult};
use crate::handlers::ssr::transcript_view::{
    ConversationView, TranscriptOptions, build_conversation, display_body, transcript_request_ids,
};
use crate::repositories::analysis::conversations::ConversationFactRow;
use futures_util::TryFutureExt;

use crate::repositories::analysis::conversations::hook_events::ConversationHookEventRow;
use crate::repositories::analysis::conversations::planes::{
    ConversationDecisionRow, ConversationSafetyRow, ConversationSkillRow, ConversationToolCallRow,
    ConversationTurnRow,
};
use crate::repositories::analytics::context_detail::{ContextHeader, ContextRequestRow};


use super::view::{MessageDoc, RequestDoc, ToolCallDoc, message_doc, request_doc, tool_call_doc};
use crate::repositories::AdminRepositories;

pub(crate) const SCHEMA_VERSION: u32 = 1;

// Why: the whole record of one conversation. Field order is the order a
// reader wants it in: who and what, then the judge, then the ledger, then the
// bodies, then the planes around them.
#[derive(Debug, Serialize)]
pub(crate) struct ConversationBundle {
    pub schema_version: u32,
    pub exported_at: DateTime<Utc>,
    pub redacted: bool,
    pub context_id: ContextId,
    pub title: Option<String>,
    pub header: HeaderDoc,
    pub facts: Option<ConversationFactRow>,
    pub requests: Vec<RequestDoc>,
    pub transcript: ConversationView,
    pub messages: Vec<MessageDoc>,
    pub tool_calls: Vec<ToolCallDoc>,
    pub tool_ledger: Vec<ConversationToolCallRow>,
    pub decisions: Vec<ConversationDecisionRow>,
    pub skills: Vec<ConversationSkillRow>,
    pub safety_findings: Vec<ConversationSafetyRow>,
    pub hook_events: Vec<ConversationHookEventRow>,
}

#[derive(Debug, Serialize)]
pub(crate) struct HeaderDoc {
    pub user_id: Option<UserId>,
    pub display_name: Option<String>,
    pub session_id: Option<SessionId>,
    pub client_session_id: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub hook_status: Option<String>,
}

fn header_doc(h: &ContextHeader) -> HeaderDoc {
    HeaderDoc {
        user_id: h.user_id.clone(),
        display_name: h.display_name.clone(),
        session_id: h.session_id.clone(),
        client_session_id: h.client_session_id.clone(),
        created_at: h.created_at,
        updated_at: h.updated_at,
        hook_status: h.hook_status.clone(),
    }
}

// Why: the reads the two detail pages perform, gathered once. The caller has
// already decided the viewer may see this owner's conversations; this only
// answers "is there a record" (`None`) and assembles it.
#[expect(
    clippy::too_many_lines,
    reason = "one bundle assembled from the conversation record and its planes"
)]
pub(crate) async fn load_conversation_bundle(
    repos: &AdminRepositories,
    context_id: &ContextId,
    opts: TranscriptOptions,
) -> AdminResult<Option<ConversationBundle>> {
    let Some(header) = repos.analytics.find_context_header(context_id).await? else {
        return Ok(None);
    };
    let client_session = header.client_session_id.as_deref();
    let (facts, requests, turns, ledger, skills, safety) = tokio::try_join!(
        repos
            .analysis
            .find_conversation_facts(context_id)
            .map_err(AdminError::from),
        repos
            .analytics
            .list_context_requests(context_id)
            .map_err(AdminError::from),
        repos
            .analysis
            .list_conversation_turns(context_id)
            .map_err(AdminError::from),
        repos
            .analysis
            .list_conversation_tool_calls(context_id, client_session)
            .map_err(AdminError::from),
        repos
            .analysis
            .list_conversation_skills(context_id)
            .map_err(AdminError::from),
        repos
            .analysis
            .list_conversation_safety_findings(context_id)
            .map_err(AdminError::from),
    )?;
    let ids = transcript_request_ids(&requests);
    let (messages, tool_calls) = tokio::try_join!(
        repos
            .analytics
            .list_messages_for_requests(&ids.messages)
            .map_err(AdminError::from),
        repos
            .analytics
            .list_tool_calls_for_requests(&ids.tool_calls)
            .map_err(AdminError::from),
    )?;
    let (decisions, hook_events) = tokio::try_join!(
        repos
            .analysis
            .list_conversation_decisions(context_id, client_session)
            .map_err(AdminError::from),
        hook_events(repos, client_session).map_err(AdminError::from),
    )?;
    let transcript = build_conversation(&messages, &tool_calls, &requests, opts);
    Ok(Some(ConversationBundle {
        schema_version: SCHEMA_VERSION,
        exported_at: Utc::now(),
        redacted: opts.redact,
        context_id: context_id.clone(),
        title: facts
            .as_ref()
            .map(|f| f.title.clone())
            .or_else(|| header.ai_title.clone())
            .or_else(|| header.name.clone()),
        header: header_doc(&header),
        facts,
        requests: request_docs(&requests, &turns),
        transcript,
        messages: messages
            .iter()
            .map(|m| message_doc(m, |body| display_body(body, opts).0))
            .collect(),
        tool_calls: tool_calls.iter().map(tool_call_doc).collect(),
        tool_ledger: ledger,
        decisions,
        skills,
        safety_findings: safety,
        hook_events,
    }))
}

async fn hook_events(
    repos: &AdminRepositories,
    client_session: Option<&str>,
) -> Result<Vec<ConversationHookEventRow>, sqlx::Error> {
    match client_session {
        Some(session) => repos.analysis.list_conversation_hook_events(session).await,
        None => Ok(Vec::new()),
    }
}

// Why: the reader's request list carries the transcript bookkeeping and the
// analysis ledger carries routing, finish reasons and safety counts for the
// same rows; one document row joins them by request id.
fn request_docs(requests: &[ContextRequestRow], turns: &[ConversationTurnRow]) -> Vec<RequestDoc> {
    requests
        .iter()
        .map(|r| {
            let turn = turns.iter().find(|t| t.request_id == r.id.as_str());
            request_doc(r, turn)
        })
        .collect()
}
