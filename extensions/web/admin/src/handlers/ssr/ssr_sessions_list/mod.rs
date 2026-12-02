//! `/admin/sessions` — the sessions list.
//!
//! A session is a conversation: one Claude Code run, or one gateway context,
//! holding every turn, tool call and side call it produced. This page lists
//! them under the caller's scope and hands each one to the conversation
//! reader at `/admin/contexts/{id}`.
//!
//! Bound to the same `?preset=&from=&to=&user_id=&error_only=&sort=&dir=&page=`
//! contract as the other AI-activity list pages, plus the `?group=&project=`
//! scope every one of them shares and `?side=1` to include conversations made
//! of side calls alone.

use std::sync::Arc;

use axum::extract::{Extension, Query, State};
use axum::response::Response;
use serde::Deserialize;
use systemprompt::identifiers::UserId;

use crate::error::{AdminError, AdminHtmlResult};
use crate::handlers::ssr::entity_urls::session_detail_url;
use crate::handlers::ssr::format::short_id;
use crate::handlers::ssr::list_view::PageWindow;
use crate::handlers::ssr::types::BreadcrumbView;
use crate::repositories::analytics::conversation_rows::{
    ConversationFilter, ConversationPage, ConversationPageMode, ConversationPageResult,
    ConversationSort, ConversationTotals,
};

use crate::repositories::AdminRepositories;
use crate::repositories::governance::filter_options::FilterOptions;
use crate::repositories::scope::{ScopeRequest, SubjectScope};
use crate::templates::AdminTemplateEngine;
use crate::types::{MarketplaceContext, UserContext};
use crate::util::time_range::{TimeRange, TimeRangeQuery, parse_time_range};

mod context;
pub(crate) mod export;
mod rows;
mod summary;
mod view;

use context::{CurrentSessionView, FilterRibbon, SessionsListPageContext};

const BASE_URL: &str = "/admin/sessions";
const PAGE_SIZE: i64 = 50;

#[derive(Debug, Deserialize)]
pub(crate) struct SessionListQuery {
    pub from: Option<String>,
    pub to: Option<String>,
    pub preset: Option<String>,
    pub user_id: Option<UserId>,
    pub error_only: Option<String>,
    pub side: Option<String>,
    pub sort: Option<String>,
    pub dir: Option<String>,
    pub page: Option<i64>,
    pub group: Option<String>,
    pub project: Option<String>,
}

pub(crate) async fn sessions_list_page(
    Extension(user_ctx): Extension<UserContext>,
    Extension(mkt_ctx): Extension<MarketplaceContext>,
    Extension(engine): Extension<AdminTemplateEngine>,
    State(repos): State<Arc<AdminRepositories>>,
    Query(query): Query<SessionListQuery>,
) -> AdminHtmlResult<Response> {
    if !user_ctx.is_console {
        return Err(AdminError::Forbidden("Admin access required.".to_owned()).into());
    }

    let range = parse_time_range(&TimeRangeQuery {
        from: query.from.clone(),
        to: query.to.clone(),
        preset: query.preset.clone(),
    });
    let page = query.page.unwrap_or(0).max(0);

    let request =
        ScopeRequest::from_query(&user_ctx, query.group.as_deref(), query.project.as_deref());
    let subjects = repos.scope.get_subject_scope(&request).await?;

    let ctx = load_sessions_data(
        &repos,
        &user_ctx,
        SessionScope {
            request: &request,
            subjects,
        },
        &query,
        SessionWindow { range, page },
    )
    .await;
    Ok(super::render_typed_page(
        &engine, "sessions", &ctx, &user_ctx, &mkt_ctx,
    ))
}

// Why: the resolved window and page travel together.
#[derive(Clone, Copy)]
struct SessionWindow {
    range: TimeRange,
    page: i64,
}

// Why: the resolved user set and the request that produced it travel together —
// the queries bind the first, the scope form re-renders the second.
struct SessionScope<'a> {
    request: &'a ScopeRequest,
    subjects: SubjectScope,
}

struct LoadedSessions {
    result: ConversationPageResult,
    previous: ConversationTotals,
    options: FilterOptions,
    filter: ConversationFilter,
    sort: ConversationSort,
    descending: bool,
}

// Why: the windowed totals apply the range themselves, to this window and
// the one before it, so the filter they take carries no bounds of its own.
async fn load_sessions(
    repos: &AdminRepositories,
    scope: &SessionScope<'_>,
    query: &SessionListQuery,
    window: SessionWindow,
) -> LoadedSessions {
    let SessionWindow { range, page } = window;
    let filter = ConversationFilter {
        user_id: query.user_id.clone().filter(|u| !u.as_str().is_empty()),
        subject_ids: scope.subjects.as_sql().map(<[String]>::to_vec),
        model: None,
        free_text: None,
        since: Some(range.from),
        until: Some(range.to),
        include_side_calls: query.side.as_deref() == Some("1"),
        error_only: query.error_only.as_deref() == Some("true"),
    };
    let totals_filter = ConversationFilter {
        since: Some(range.from - (range.to - range.from)),
        until: Some(range.from),
        ..filter.clone()
    };
    let sort = ConversationSort::parse_conversation_sort(query.sort.as_deref());
    let descending = query.dir.as_deref() != Some("asc");
    let conversation_page = ConversationPage {
        sort,
        descending,
        limit: PAGE_SIZE,
        offset: page * PAGE_SIZE,
    };

    let (list_res, totals_res, options_res) = tokio::join!(
        repos.analytics.load_conversation_page(
            &filter,
            conversation_page,
            ConversationPageMode::All
        ),
        repos.analytics.get_conversation_totals(&totals_filter),
        repos.governance.get_filter_options(range),
    );
    LoadedSessions {
        result: list_res.unwrap_or_else(|e| {
            tracing::warn!(error = %e, "load_conversation_page failed");
            ConversationPageResult::default()
        }),
        previous: totals_res.unwrap_or_else(|e| {
            tracing::warn!(error = %e, "get_conversation_totals failed");
            ConversationTotals::default()
        }),
        options: options_res
            .inspect_err(|e| tracing::warn!(error = %e, "get_filter_options failed"))
            .unwrap_or_default(),
        filter,
        sort,
        descending,
    }
}

async fn load_sessions_data(
    repos: &AdminRepositories,
    user_ctx: &UserContext,
    scope: SessionScope<'_>,
    query: &SessionListQuery,
    window: SessionWindow,
) -> SessionsListPageContext {
    let SessionWindow { range, page } = window;
    let loaded = load_sessions(repos, &scope, query, window).await;
    let items = loaded.result.conversations;
    let current = loaded.result.totals;
    let total = current.conversations;
    let error_only = loaded.filter.error_only;
    let show_side = loaded.filter.include_side_calls;

    let preset = preset_str(query, range);
    let export_query = crate::export::view::query_string(&[
        ("preset", Some(preset.as_str())),
        ("from", Some(&range.from.to_rfc3339())),
        ("to", Some(&range.to.to_rfc3339())),
        ("user_id", query.user_id.as_ref().map(UserId::as_str)),
        ("error_only", query.error_only.as_deref()),
        ("side", query.side.as_deref()),
        ("sort", query.sort.as_deref()),
        ("dir", query.dir.as_deref()),
        ("group", query.group.as_deref()),
        ("project", query.project.as_deref()),
    ]);
    let session_rows: Vec<_> = items.iter().map(rows::session_row).collect();
    let has_sessions = !session_rows.is_empty();
    let shown_rows = i64::try_from(session_rows.len()).unwrap_or(PAGE_SIZE);
    let page_window = PageWindow::new(page, PAGE_SIZE, total, shown_rows, "conversations");

    SessionsListPageContext {
        page: "sessions",
        title: "Sessions",
        breadcrumbs: vec![
            BreadcrumbView::link("AI activity", "/admin/analytics"),
            BreadcrumbView::current("Sessions"),
        ],
        current: current_session_view(repos, user_ctx).await,
        time_range: view::time_range_context(range, &preset),
        filter_ribbon: FilterRibbon {
            base_url: BASE_URL,
            preserved: view::build_preserved(query, range, &preset),
            options: view::annotate_options(
                &loaded.options.users,
                loaded.filter.user_id.as_ref().map(UserId::as_str),
            ),
            chips: view::build_chips(query),
        },
        scope_filter: view::scope_filter(
            repos,
            user_ctx,
            &view::SessionScopeFilterArgs {
                request: scope.request,
                query,
                range,
                preset: &preset,
            },
        )
        .await,
        stats: summary::stats_view(&current, &loaded.previous),
        sessions: session_rows,
        has_sessions,
        total_count: total,
        count_label: format!("{total} conversations"),
        pagination: view::build_pagination(query, page_window),
        sort_headers: summary::build_sort_headers(query, loaded.sort, loaded.descending),
        error_only,
        error_toggle_url: view::error_toggle_url(query, error_only),
        show_side,
        side_toggle_url: view::side_toggle_url(query, show_side),
        export: crate::export::ExportView::single("sessions", &export_query)
            .with_transcripts(crate::export::view::TranscriptSource::Sessions),
    }
}

fn preset_str(query: &SessionListQuery, range: TimeRange) -> String {
    if let Some(p) = query.preset.as_deref()
        && !p.is_empty()
    {
        return p.to_owned();
    }
    if query.from.is_some() && query.to.is_some() {
        return "custom".to_owned();
    }
    range.preset.as_str().to_owned()
}

// Why: a browser session that has made no AI request has no session page, so
// it is named without a link rather than linked to a 404.
async fn current_session_view(
    repos: &AdminRepositories,
    user_ctx: &UserContext,
) -> CurrentSessionView {
    let session_id = user_ctx.session_id.clone();
    let recorded = match &session_id {
        Some(id) => repos
            .analytics
            .find_session_header(id)
            .await
            .inspect_err(|e| tracing::warn!(error = %e, "find_session_header failed"))
            .ok()
            .flatten()
            .is_some(),
        None => false,
    };
    let session_url = session_id
        .as_ref()
        .filter(|_| recorded)
        .map(session_detail_url);
    CurrentSessionView {
        username: user_ctx.username.clone(),
        session_id_short: session_id.as_ref().map(|s| short_id(s.as_str())),
        session_url,
        session_id,
    }
}
