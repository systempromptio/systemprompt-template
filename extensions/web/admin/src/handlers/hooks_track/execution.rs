//! A tool result a hook reports, recorded as an execution and its artifact.
//!
//! `PostToolUse` and `PostToolUseFailure` carry what a tool returned. When
//! the call names a host the instance's catalog holds (`x-systemprompt-host`),
//! the result goes to the artifact ingest under that host's
//! [`ExecutionSource`], keyed by the client's `tool_use_id`, so a harness
//! device's call is stored as `hook_harness` once the services manifest
//! declares the `harness` external agent `host_owned`. A call that names no
//! such host records no execution here. The ingest runs off the request path.

use systemprompt::extension::mcp::artifacts::{DynToolResultIngest, IngestRequest};
use systemprompt::identifiers::{
    Actor, AgentName, AiToolCallId, ContextId, McpToolName, SessionId, TraceId, UserId,
};
use systemprompt::mcp::{from_hook_failure, from_hook_response};
use systemprompt::models::RequestContext;
use systemprompt::models::auth::UserType;
use systemprompt::models::mcp::ExecutionSource;

use crate::types::webhook::{HookEvent, HookEventPayload};

pub(super) fn ingest_request(
    source: ExecutionSource,
    user_id: &UserId,
    payload: &HookEventPayload,
) -> Option<IngestRequest> {
    let (tool_name, tool_use_id, input, result) = match &payload.event {
        HookEvent::PostToolUse(d) => (
            &d.name,
            &d.use_id,
            &d.input,
            from_hook_response(&d.response),
        ),
        HookEvent::PostToolUseFailure(d) => (
            &d.tool_name,
            &d.tool_use_id,
            &d.tool_input,
            from_hook_failure(&d.error),
        ),
        _ => return None,
    };
    if tool_name.is_empty() || tool_use_id.is_empty() {
        return None;
    }
    let session_id = SessionId::new(payload.session_id());
    let ctx = RequestContext::new(
        session_id.clone(),
        TraceId::generate(),
        ContextId::derived_from_owned_session(user_id, session_id.as_str()),
        AgentName::system(),
        Actor::user(user_id.clone()),
    )
    .with_user_type(UserType::User);
    Some(IngestRequest {
        result,
        tool_name: McpToolName::new(tool_name.as_str()),
        server_name: None,
        ai_tool_call_id: Some(AiToolCallId::new(tool_use_id.as_str())),
        mcp_execution_id: None,
        ctx,
        skill: None,
        source,
        started_at: None,
        input: Some(input.clone()),
    })
}

pub(super) fn spawn_ingest(
    tasks: &systemprompt::traits::BackgroundTasks,
    ingest: DynToolResultIngest,
    request: IngestRequest,
) {
    tasks.spawn("hooks.tool_result_ingest", async move {
        let tool_use_id = request.ai_tool_call_id.clone();
        let source = request.source.clone();
        if let Err(error) = ingest.ingest(request).await {
            tracing::warn!(
                %error,
                %source,
                ?tool_use_id,
                "hook tool result could not be ingested as an artifact"
            );
        }
    });
}
