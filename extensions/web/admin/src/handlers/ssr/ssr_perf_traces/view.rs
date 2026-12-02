//! View-model assembly for the Trace Explorer list page.
//!
//! Pure functions that turn repository rows + the parsed query into the typed
//! context the `perf-traces` template renders: filter ribbon, chips,
//! pagination, per-trace rows, and the display formatting they depend on.

use systemprompt::identifiers::{AgentId, UserId};
use urlencoding::encode as urlencode;

use crate::handlers::ssr::list_view::{
    AnnotatedOption, Chip, PageWindow, Pagination, Preserved, ScopeFilterView, TimeRangeContext,
    scope_filter_view,
};
use crate::repositories::governance::filter_options::{FilterOption, FilterOptions};
use crate::repositories::scope::ScopeRequest;
use crate::repositories::traces::{TraceFilter, TraceSortColumn, TraceSortDir};
use crate::types::UserContext;
use crate::util::time_range::TimeRange;

use super::context::TraceFilterOptionsView;
use super::{BASE_URL, TraceListQuery, empty_to_none};
use crate::repositories::AdminRepositories;

pub(super) const fn sort_col_to_str(c: TraceSortColumn) -> &'static str {
    match c {
        TraceSortColumn::StartedAt => "started_at",
        TraceSortColumn::Duration => "duration",
        TraceSortColumn::SpanCount => "spans",
        TraceSortColumn::Cost => "cost",
        TraceSortColumn::Tokens => "tokens",
    }
}

pub(super) const fn sort_dir_to_str(d: TraceSortDir) -> &'static str {
    match d {
        TraceSortDir::Asc => "asc",
        TraceSortDir::Desc => "desc",
    }
}

pub(super) fn time_range_context(range: TimeRange, preset: &str) -> TimeRangeContext {
    TimeRangeContext {
        preset: preset.to_owned(),
        from: range.from.to_rfc3339(),
        to: range.to.to_rfc3339(),
        base_url: BASE_URL,
        query: "",
        rejected: range.rejected_bounds,
    }
}

pub(super) fn build_preserved(
    query: &TraceListQuery,
    range: TimeRange,
    preset: &str,
) -> Vec<Preserved> {
    let mut out = vec![
        Preserved {
            name: "preset",
            value: preset.to_owned(),
        },
        Preserved {
            name: "from",
            value: range.from.to_rfc3339(),
        },
        Preserved {
            name: "to",
            value: range.to.to_rfc3339(),
        },
    ];
    if query.error_only.as_deref() == Some("true") {
        out.push(Preserved {
            name: "error_only",
            value: "true".to_owned(),
        });
    }
    if query.deny_only.as_deref() == Some("true") {
        out.push(Preserved {
            name: "deny_only",
            value: "true".to_owned(),
        });
    }
    out
}

// Why: the scope selects are their own GET form beside the identity ribbon, so
// they carry the same preserved window and flags the ribbon does, and the group
// and project chosen in the ribbon's own preserved set are dropped in favour of
// the selects' values.
pub(super) struct TraceScopeFilterArgs<'a> {
    pub request: &'a ScopeRequest,
    pub query: &'a TraceListQuery,
    pub range: TimeRange,
    pub preset: &'a str,
}

pub(super) async fn scope_filter(
    repos: &AdminRepositories,
    user_ctx: &UserContext,
    args: &TraceScopeFilterArgs<'_>,
) -> ScopeFilterView {
    let TraceScopeFilterArgs {
        request,
        query,
        range,
        preset,
    } = *args;
    let mut hidden: Vec<(String, String)> = build_preserved(query, range, preset)
        .into_iter()
        .map(|p| (p.name.to_owned(), p.value))
        .collect();
    for (name, value) in [
        ("user_id", query.user_id.as_ref().map(UserId::as_str)),
        ("agent_id", query.agent_id.as_ref().map(AgentId::as_str)),
        ("agent_scope", query.agent_scope.as_deref()),
        ("policy", query.policy.as_deref()),
        ("decision", query.decision.as_deref()),
        ("sort", query.sort.as_deref()),
        ("dir", query.dir.as_deref()),
    ] {
        hidden.push((name.to_owned(), value.unwrap_or_default().to_owned()));
    }
    scope_filter_view(repos, user_ctx, request, BASE_URL, hidden).await
}

pub(super) fn build_chips(query: &TraceListQuery) -> Vec<Chip> {
    const GROUPS: &[(&str, &str)] = &[
        ("user_id", "User"),
        ("agent_id", "Agent"),
        ("agent_scope", "Scope"),
        ("policy", "Policy"),
        ("decision", "Decision"),
    ];
    let mut chips = Vec::new();
    for (param, label) in GROUPS {
        let val = match *param {
            "user_id" => query.user_id.as_ref().map(UserId::as_str),
            "agent_id" => query.agent_id.as_ref().map(AgentId::as_str),
            "agent_scope" => query.agent_scope.as_deref(),
            "policy" => query.policy.as_deref(),
            "decision" => query.decision.as_deref(),
            _ => None,
        };
        let Some(v) = empty_to_none(val) else {
            continue;
        };
        chips.push(Chip {
            group_label: label,
            label: v.to_owned(),
            value: v.to_owned(),
            remove_url: chip_remove_url(query, param),
        });
    }
    chips
}

fn chip_remove_url(query: &TraceListQuery, drop: &str) -> String {
    let qs = preserved_query_string(query, &[drop]);
    if qs.is_empty() {
        BASE_URL.to_owned()
    } else {
        format!("{BASE_URL}?{qs}")
    }
}

pub(super) fn preserved_query_string(query: &TraceListQuery, drop: &[&str]) -> String {
    let pairs: [(&str, Option<&str>); 14] = [
        ("group", query.group.as_deref()),
        ("project", query.project.as_deref()),
        ("preset", query.preset.as_deref()),
        ("from", query.from.as_deref()),
        ("to", query.to.as_deref()),
        ("user_id", query.user_id.as_ref().map(UserId::as_str)),
        ("agent_id", query.agent_id.as_ref().map(AgentId::as_str)),
        ("agent_scope", query.agent_scope.as_deref()),
        ("policy", query.policy.as_deref()),
        ("decision", query.decision.as_deref()),
        ("error_only", query.error_only.as_deref()),
        ("deny_only", query.deny_only.as_deref()),
        ("sort", query.sort.as_deref()),
        ("dir", query.dir.as_deref()),
    ];
    pairs
        .iter()
        .filter(|(name, _)| !drop.contains(name))
        .filter_map(|(name, val)| {
            val.filter(|s| !s.is_empty())
                .map(|v| format!("{}={}", name, urlencode(v)))
        })
        .collect::<Vec<_>>()
        .join("&")
}

pub(super) fn annotate_options(
    options: &FilterOptions,
    filter: &TraceFilter<'_>,
) -> TraceFilterOptionsView {
    TraceFilterOptionsView {
        users: annotate_group(&options.users, filter.user_id),
        agents: annotate_group(&options.agents, filter.agent_id),
        agent_scopes: annotate_group(&options.agent_scopes, filter.agent_scope),
        policies: annotate_group(&options.policies, filter.policy),
        decisions: annotate_group(&options.decisions, filter.decision),
    }
}

fn annotate_group(items: &[FilterOption], selected: Option<&str>) -> Vec<AnnotatedOption> {
    items
        .iter()
        .map(|o| AnnotatedOption {
            id: o.id.clone(),
            label: o.label.clone(),
            count: o.count,
            selected: selected.is_some_and(|s| s == o.id),
        })
        .collect()
}

pub(super) fn build_pagination(query: &TraceListQuery, window: PageWindow) -> Pagination {
    let page = window.index;
    let qs = preserved_query_string(query, &["page"]);
    let prefix = if qs.is_empty() {
        format!("{BASE_URL}?")
    } else {
        format!("{BASE_URL}?{qs}&")
    };
    let prev_url = (page > 0).then(|| format!("{prefix}page={}", page - 1));
    let next_url = (page + 1 < window.total_pages).then(|| format!("{prefix}page={}", page + 1));
    let (first_row, last_row) = window.bounds();
    Pagination {
        current_page: page + 1,
        total_pages: window.total_pages,
        first_row,
        last_row,
        total_rows: window.total_rows,
        noun: window.noun,
        has_prev: prev_url.is_some(),
        has_next: next_url.is_some(),
        prev_url,
        next_url,
    }
}

pub(super) fn export_view(
    query: &TraceListQuery,
    range: TimeRange,
    preset: &str,
) -> crate::export::ExportView {
    crate::export::ExportView::single(
        "traces",
        &crate::export::view::query_string(&[
            ("preset", Some(preset)),
            ("from", Some(&range.from.to_rfc3339())),
            ("to", Some(&range.to.to_rfc3339())),
            ("user_id", query.user_id.as_ref().map(UserId::as_str)),
            ("agent_id", query.agent_id.as_ref().map(AgentId::as_str)),
            ("agent_scope", query.agent_scope.as_deref()),
            ("policy", query.policy.as_deref()),
            ("decision", query.decision.as_deref()),
            ("error_only", query.error_only.as_deref()),
            ("deny_only", query.deny_only.as_deref()),
            ("sort", query.sort.as_deref()),
            ("dir", query.dir.as_deref()),
            ("group", query.group.as_deref()),
            ("project", query.project.as_deref()),
        ]),
    )
}
