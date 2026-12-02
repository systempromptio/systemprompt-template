//! The pieces every filtered entity-list page renders the same way.
//!
//! Every filtered list page binds to the same URL contract —
//! `?preset=&from=&to=&<facet>=&page=` — and feeds the same
//! `components/time-range`, `components/identity-filter-ribbon` and pagination
//! partials. The types below are the serialisation those partials read, and
//! the functions build them from a page's own query parameters expressed as a
//! `(name, value)` slice, so a list page supplies its parameter list and
//! inherits the behaviour rather than copying it.

pub(crate) use crate::pagination::PageWindow;

use crate::handlers::ssr::types::SelectOption;
use crate::util::time_range::TimeRange;
use serde::Serialize;
use std::collections::BTreeMap;


use crate::repositories::AdminRepositories;
use crate::repositories::scope::ScopeRequest;
use crate::types::UserContext;

// Why: what a page of anything holds on this console, as one constant rather
// than a `const PAGE_SIZE: i64 = 50` per page that merely happens to agree.
pub(crate) const DEFAULT_PAGE_SIZE: i64 = 50;


#[derive(Debug, Clone, Serialize)]
pub(crate) struct HiddenFieldView {
    pub name: String,
    pub value: String,
}

// Why: The `components/scope-filter` partial's context: the two selects an
// admin narrows a listing with, `group` and `project`. Hidden for everyone
// else — a non-console caller's scope is their own groups and nothing on the
// page can widen it.
#[derive(Debug, Clone, Default, Serialize)]
pub(crate) struct ScopeFilterView {
    pub show: bool,
    pub base_url: String,
    pub groups: Vec<SelectOption>,
    pub projects: Vec<SelectOption>,
    pub hidden: Vec<HiddenFieldView>,
}

// Why: Why: the option lists are read here rather than passed in so that every
// list page inherits the same filter by calling one function, and a group
// created in the dashboard appears on all of them at once. A failed read
// degrades to the "all" option alone rather than failing the page.
pub(crate) async fn scope_filter_view(
    repos: &AdminRepositories,
    user_ctx: &UserContext,
    scope: &ScopeRequest,
    base_url: &str,
    hidden: Vec<(String, String)>,
) -> ScopeFilterView {
    if !user_ctx.is_console {
        return ScopeFilterView::default();
    }
    let (group_rows, project_rows) =
        tokio::join!(repos.groups.list_groups(), repos.projects.list_projects());
    let groups = group_rows
        .unwrap_or_default()
        .into_iter()
        .map(|g| (g.id.as_str().to_owned(), g.name))
        .collect();
    let projects = project_rows
        .unwrap_or_default()
        .into_iter()
        .map(|p| (p.id.as_str().to_owned(), p.name))
        .collect();
    scope_filter_from_names(
        user_ctx,
        scope,
        base_url,
        hidden,
        ScopeNames {
            groups: &groups,
            projects: &projects,
        },
    )
}

// Why: Carries display names for the containers a scope filter can select.
#[derive(Clone, Copy)]
pub(crate) struct ScopeNames<'a> {
    pub(crate) groups: &'a BTreeMap<String, String>,
    pub(crate) projects: &'a BTreeMap<String, String>,
}

pub(crate) fn scope_filter_from_names(
    user_ctx: &UserContext,
    scope: &ScopeRequest,
    base_url: &str,
    hidden: Vec<(String, String)>,
    names: ScopeNames<'_>,
) -> ScopeFilterView {
    let ScopeNames { groups, projects } = names;
    ScopeFilterView {
        show: user_ctx.is_console,
        base_url: base_url.to_owned(),
        groups: options(
            "All groups",
            scope.group.as_deref(),
            groups.iter().map(|(id, name)| (id.clone(), name.clone())),
        ),
        projects: options(
            "All projects",
            scope.project.as_deref(),
            projects.iter().map(|(id, name)| (id.clone(), name.clone())),
        ),
        hidden: hidden
            .into_iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(name, value)| HiddenFieldView { name, value })
            .collect(),
    }
}

fn options(
    all_label: &str,
    selected: Option<&str>,
    rows: impl Iterator<Item = (String, String)>,
) -> Vec<SelectOption> {
    let mut out = vec![SelectOption {
        value: String::new(),
        label: all_label.to_owned(),
        selected: selected.is_none(),
    }];
    out.extend(rows.map(|(value, label)| SelectOption {
        selected: selected == Some(value.as_str()),
        value,
        label,
    }));
    out
}

#[derive(Debug, Serialize)]
pub(crate) struct TimeRangeContext {
    pub(crate) preset: String,
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) base_url: &'static str,
    pub(crate) query: String,
    // Why: the template gates its widened-window notice on
    // `{{#if time_range.auto_widened}}`, so an absent key means "not widened".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) auto_widened: Option<&'static str>,
    pub(crate) rejected: bool,
}

#[cfg(feature = "agents")]
#[derive(Debug, Clone, Copy)]
pub(crate) struct PagedWindow {
    pub(crate) range: TimeRange,
    pub(crate) page: i64,
}

impl TimeRangeContext {
    #[cfg(feature = "gateway")]
    #[must_use]
    pub(crate) fn rfc3339(range: TimeRange, preset: String, base_url: &'static str) -> Self {
        Self {
            preset,
            from: range.from.to_rfc3339(),
            to: range.to.to_rfc3339(),
            base_url,
            query: String::new(),
            auto_widened: None,
            rejected: range.rejected_bounds,
        }
    }

    #[must_use]
    pub(crate) fn local(range: TimeRange, preset: Option<String>, base_url: &'static str) -> Self {
        Self {
            preset: preset.unwrap_or_else(|| "7d".to_owned()),
            from: range.from.format("%Y-%m-%dT%H:%M").to_string(),
            to: range.to.format("%Y-%m-%dT%H:%M").to_string(),
            base_url,
            query: String::new(),
            auto_widened: None,
            rejected: range.rejected_bounds,
        }
    }
}

#[cfg(feature = "agents")]
#[derive(Debug, Serialize)]
pub(crate) struct Preserved {
    pub(crate) name: &'static str,
    pub(crate) value: String,
}

#[cfg(feature = "agents")]
#[derive(Debug, Serialize)]
pub(crate) struct AnnotatedOption {
    pub(crate) id: String,
    pub(crate) label: String,
    pub(crate) count: i64,
    pub(crate) selected: bool,
}

#[cfg(any(feature = "gateway", feature = "agents"))]
#[derive(Debug, Serialize)]
pub(crate) struct Chip {
    pub(crate) group_label: &'static str,
    pub(crate) label: String,
    pub(crate) value: String,
    pub(crate) remove_url: String,
}

// Why: every list page computes the same two URLs, the same two booleans
// derived from them and the same 1-based `current_page` off a zero-based
// window. `page_url` is the one thing a page genuinely owns — its own URL
// shape — so it is all a page supplies.
pub(crate) fn paginate(window: PageWindow, page_url: impl Fn(i64) -> String) -> Pagination {
    let page = window.index;
    let prev_url = (page > 0).then(|| page_url(page - 1));
    let next_url = (page + 1 < window.total_pages).then(|| page_url(page + 1));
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

// Why: the common case — a prefix already ending in `?` or `&`, with the page
// number last.
#[cfg(feature = "agents")]
pub(crate) fn paginate_prefixed(window: PageWindow, prefix: &str) -> Pagination {
    paginate(window, |page| format!("{prefix}page={page}"))
}

#[derive(Debug, Serialize)]
pub(crate) struct Pagination {
    pub(crate) current_page: i64,
    pub(crate) total_pages: i64,
    // Why: 1-based row range for "Showing 1-50 of 54"; `first_row` is 0 only
    // when the page is empty.
    pub(crate) first_row: i64,
    pub(crate) last_row: i64,
    pub(crate) total_rows: i64,
    pub(crate) noun: &'static str,
    pub(crate) has_prev: bool,
    pub(crate) has_next: bool,
    pub(crate) prev_url: Option<String>,
    pub(crate) next_url: Option<String>,
}

// Why: a page's filters as `(name, value)` pairs, dropping the ones a link
// replaces and URL-encoding the rest. The pairs are the only part a page owns;
// the filtering and the encoding are not. `extra` carries the numeric
// parameters that are not `Option<&str>` — a page number, an SLO threshold.
pub(crate) fn query_string_dropping(
    pairs: &[(&str, Option<&str>)],
    extra: &[(&str, Option<i64>)],
    drop: &[&str],
) -> String {
    let mut parts: Vec<String> = pairs
        .iter()
        .filter(|(name, _)| !drop.contains(name))
        .filter_map(|(name, value)| {
            value
                .filter(|v| !v.is_empty())
                .map(|v| format!("{name}={}", urlencoding::encode(v)))
        })
        .collect();
    parts.extend(
        extra
            .iter()
            .filter(|(name, _)| !drop.contains(name))
            .filter_map(|(name, value)| value.map(|v| format!("{name}={v}"))),
    );
    parts.join("&")
}
