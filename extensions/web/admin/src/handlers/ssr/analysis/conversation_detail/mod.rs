//! `/admin/analysis/conversations/{context_id}` — one conversation, every
//! plane: the record's header and KPIs, per-turn charts (tokens, cost,
//! latency), the turn ledger, every tool call from the ledger, every
//! governance decision, every safety finding, the skills invoked with the
//! marketplace version served at the time — and the judge's one label with
//! its rationale, plus the button that asks for it again.

use crate::handlers::ssr::page::Console;
use crate::repositories::AdminRepositories;

mod context;
mod figures;
mod rows;
mod views;

use std::sync::Arc;

use axum::extract::{Form, Path, State};
use axum::http::HeaderMap;
use axum::response::{Redirect, Response};
use systemprompt::identifiers::ContextId;

use crate::error::{AdminError, AdminHtmlResult};
use crate::handlers::ssr::analysis_urls::analysis_conversation_url;
use crate::handlers::ssr::page::Page;
use crate::repositories::analysis::conversations::ConversationFactRow;


use crate::types::UserContext;

use context::{Planes, build_context};

fn parse_context(raw: &str) -> Result<ContextId, AdminError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 128 {
        return Err(AdminError::BadRequest(
            "A conversation id is required.".to_owned(),
        ));
    }
    ContextId::try_new(trimmed)
        .map_err(|_invalid| AdminError::BadRequest("That is not a conversation id.".to_owned()))
}

async fn load_visible(
    repos: &AdminRepositories,
    user: &UserContext,
    context_id: &ContextId,
) -> Result<ConversationFactRow, AdminError> {
    // Why: 404, not 403, for an owner outside the caller's view — the same
    // answer as a missing id, so the URL is no oracle for other people's ids.
    let not_found = || AdminError::NotFound("No conversation matches that id.".to_owned());
    if !repos
        .analysis
        .refresh_conversation_facts(context_id)
        .await?
    {
        return Err(not_found());
    }
    let facts = repos
        .analysis
        .find_conversation_facts(context_id)
        .await?
        .ok_or_else(not_found)?;
    if !repos.scope.may_view(user, Some(&facts.user_id)).await? {
        return Err(not_found());
    }
    Ok(facts)
}

pub(crate) async fn page(
    shell: Page,
    State(repos): State<Arc<AdminRepositories>>,
    Path(context_id): Path<String>,
) -> AdminHtmlResult<Response> {
    if !shell.user.is_console {
        return Err(AdminError::Forbidden("Console access required".into()).into());
    }
    let context_id = parse_context(&context_id)?;
    let facts = load_visible(&repos, &shell.user, &context_id).await?;
    let session = facts.client_session_id.as_deref();
    let (turns, tools, decisions, skills, safety) = tokio::join!(
        repos.analysis.list_conversation_turns(&context_id),
        repos
            .analysis
            .list_conversation_tool_calls(&context_id, session),
        repos
            .analysis
            .list_conversation_decisions(&context_id, session),
        repos.analysis.list_conversation_skills(&context_id),
        repos
            .analysis
            .list_conversation_safety_findings(&context_id),
    );
    let (turns, tools, decisions, skills, safety) = (turns?, tools?, decisions?, skills?, safety?);
    let context = build_context(
        &facts,
        &Planes {
            turns: &turns,
            tools: &tools,
            decisions: &decisions,
            skills: &skills,
            safety: &safety,
        },
        shell.user.is_console,
    );
    Ok(crate::handlers::ssr::render_typed_page(
        &shell.engine,
        "analysis-conversation",
        &context,
        &shell.user,
        &shell.marketplace,
    ))
}

// Why: where the Judge button returns to — the list it was pressed on when
// the form says so, else this conversation's own page.
#[derive(Debug, Default, serde::Deserialize)]
pub(crate) struct JudgeNowForm {
    pub back: Option<String>,
}

// Why: `POST …/{context_id}/judge` — ask the judge for this conversation now.
// The row is queued as a manual request and the next `conversation_judge`
// tick (within five minutes) reads it, whatever the profile's automatic switch.
pub(crate) async fn judge_now(
    console: Console,
    State(repos): State<Arc<AdminRepositories>>,
    Path(context_id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<JudgeNowForm>,
) -> AdminHtmlResult<Redirect> {
    let Console { env, page: shell } = console;
    if !shell.user.is_console {
        return Err(AdminError::Forbidden("Console access required".into()).into());
    }
    crate::handlers::shared::require_write_origin(&env, &headers)?;
    let context_id = parse_context(&context_id)?;
    load_visible(&repos, &shell.user, &context_id).await?;
    repos
        .analysis
        .insert_manual_judgement(&context_id, &shell.user.user_id)
        .await?;
    tracing::info!(
        context_id = %context_id,
        requested_by = %shell.user.user_id,
        "conversation queued for the judge from the console"
    );
    let back = form
        .back
        .filter(|b| b.starts_with("/admin/analysis/"))
        .unwrap_or_else(|| analysis_conversation_url(&context_id));
    Ok(Redirect::to(&back))
}
