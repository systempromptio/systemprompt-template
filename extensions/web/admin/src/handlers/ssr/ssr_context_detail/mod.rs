//! `/admin/contexts/{context_id}` — the conversation reader.
//!
//! Renders the title bar, stat strip and one of three tabs (`?tab=`): the
//! turn-by-turn conversation, the request rollup with each request's kind,
//! and what the session touched.

mod context;
mod data;

use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::response::Response;
use serde::Deserialize;
use systemprompt::identifiers::ContextId;

use crate::error::{AdminError, AdminHtmlResult};
use crate::handlers::ssr::page::Page;
use crate::handlers::ssr::transcript_view::transcript_request_ids;
use crate::repositories::AdminRepositories;
use crate::repositories::analytics::context_detail::ContextHeader;
use crate::types::UserContext;
use data::{DetailInputs, build_detail_data, default_kpis, resolve_tab};

#[derive(Debug, Deserialize)]
pub(crate) struct ContextTabQuery {
    tab: Option<String>,
}

pub(crate) async fn context_detail_page(
    shell: Page,
    State(repos): State<Arc<AdminRepositories>>,
    Path(context_id): Path<String>,
    Query(query): Query<ContextTabQuery>,
) -> AdminHtmlResult<Response> {
    // Why: this instance has no participant tier, so the conversation reader
    // stays a console page, as it was before the analysis port; `may_view`
    // below still decides which owners a console caller can open.
    if !shell.user.is_console {
        return Err(AdminError::Forbidden("Admin access required.".to_owned()).into());
    }
    let (context_id, header) = find_visible_header(&repos, &shell.user, &context_id).await?;

    // Why: two phases, because the bodies are fetched by request id — see the
    // repository module head. The request list names the handful of requests
    // the transcript is built from.
    let (kpis_res, requests_res) = tokio::join!(
        repos.analytics.get_context_kpis(&context_id),
        repos.analytics.list_context_requests(&context_id),
    );

    let kpis = kpis_res.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "get_context_kpis failed");
        default_kpis()
    });
    let requests = requests_res.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "list_context_requests failed");
        Vec::new()
    });

    let ids = transcript_request_ids(&requests);
    let (messages_res, tool_calls_res) = tokio::join!(
        repos.analytics.list_messages_for_requests(&ids.messages),
        repos
            .analytics
            .list_tool_calls_for_requests(&ids.tool_calls),
    );
    let messages = messages_res.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "list_messages_for_requests failed");
        Vec::new()
    });
    // Why: the transcript interleaves messages and tool calls under one empty
    // state, and no KPI counts tool calls — so losing these renders a
    // complete-looking conversation with every tool invocation silently removed
    // and nothing anywhere on the page indicating an omission. On a surface
    // whose purpose is evidencing what an agent did, that is redaction, not
    // degradation.
    let tool_calls = tool_calls_res?;

    // Why: only a context that belongs to a session has entity links; a
    // gateway-only context has no hook events, so the panel is legitimately
    // empty rather than missing.
    let entity_links = match header.session_id.as_ref() {
        Some(session_id) => repos
            .dashboard
            .list_session_entity_links(session_id)
            .await
            .unwrap_or_else(|e| {
                tracing::warn!(error = %e, "list_session_entity_links failed");
                Vec::new()
            }),
        None => Vec::new(),
    };

    let data = build_detail_data(
        &header,
        &DetailInputs {
            kpis: &kpis,
            requests: &requests,
            messages: &messages,
            tool_calls: &tool_calls,
            entity_links: &entity_links,
            active_tab: resolve_tab(query.tab.as_deref()),
        },
    );

    Ok(crate::handlers::ssr::render_typed_page(
        &shell.engine,
        "context-detail",
        &data,
        &shell.user,
        &shell.marketplace,
    ))
}

const NOT_FOUND: &str = "No conversation, AI request, or message rows match that context id.";

// Why: 404, not 403, for an owner outside the caller's view — the same answer
// as a missing id, so the URL is no oracle for other people's ids.
async fn find_visible_header(
    repos: &AdminRepositories,
    user: &UserContext,
    raw_id: &str,
) -> AdminHtmlResult<(ContextId, ContextHeader)> {
    let not_found = || AdminError::NotFound(NOT_FOUND.to_owned()).into();
    let Ok(context_id) = ContextId::try_new(raw_id.trim()) else {
        return Err(not_found());
    };
    let Some(header) = repos.analytics.find_context_header(&context_id).await? else {
        return Err(not_found());
    };
    if !repos.scope.may_view(user, header.user_id.as_ref()).await? {
        return Err(not_found());
    }
    Ok((context_id, header))
}
