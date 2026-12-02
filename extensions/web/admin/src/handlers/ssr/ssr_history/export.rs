//! The history listings as the export surface reads them: the same scope,
//! search and side-call toggle the page applies, through the page's own query
//! type.

use systemprompt::identifiers::UserId;

use crate::error::AdminError;
use crate::export::view::TranscriptSource;
use crate::repositories::analytics::conversations::{HistoryFilter, HistoryItem};
use crate::types::UserContext;

use super::window::HistoryWindow;
use super::{HistoryQuery, HistoryView, scope_user_ids};
use crate::repositories::AdminRepositories;

// Why: the export is the listing the reader sees — their own scope, the same
// search — through the page's own query type.
// What an export asks of the history listing, as opposed to who is asking.
pub(crate) struct ExportRequest {
    pub query: HistoryQuery,
    pub view: HistoryView,
    pub limit: i64,
}

pub(crate) async fn export_rows(
    repos: &AdminRepositories,
    user_ctx: &UserContext,
    request: ExportRequest,
) -> Result<(Vec<HistoryItem>, i64), AdminError> {
    let ExportRequest { query, view, limit } = request;
    let scope = view.scope(user_ctx);
    let scope_ids = scope_user_ids(&scope, &query, "export")?;
    let (since, until) = HistoryWindow::of(&query).bounds();
    Ok(repos
        .analytics
        .list_history_items(
            HistoryFilter {
                scope_user_ids: scope_ids.as_deref(),
                search: query.q.as_deref(),
                include_side_calls: query.show_side(),
                since,
                until,
            },
            limit,
            0,
        )
        .await?)
}

// Why: the export opens on the listing the reader is looking at — the same
// search, user, side calls and window — and offers the same set as full
// transcripts, one conversation per line.
pub(super) fn export_view(
    query: &HistoryQuery,
    view: HistoryView,
    window: &HistoryWindow,
) -> crate::export::ExportView {
    let source = match view {
        HistoryView::Org => TranscriptSource::Conversations,
        HistoryView::Own => TranscriptSource::History,
    };
    let window_pairs = window.pairs();
    let mut pairs = vec![
        ("q", query.q.as_deref()),
        ("user_id", query.user_id.as_ref().map(UserId::as_str)),
        ("side", query.side.as_deref()),
    ];
    pairs.extend(window_pairs.iter().map(|(k, v)| (*k, Some(v.as_str()))));
    crate::export::ExportView::single(view.dataset(), &crate::export::view::query_string(&pairs))
        .with_transcripts(source)
}
