//! Data-collection orchestration for the Inference Requests page.
//!
//! Resolves the effective time range (honouring an explicit user pick, else
//! auto-widening 24h -> 7d -> 30d until a window has rows), then runs only the
//! queries the active tab actually renders. Every `Result` collapses into a
//! logged default so a single failed query never takes the whole page down.

use std::sync::Arc;


use crate::repositories::analytics::request_stats::{LatencyBucket, RequestStats, TimeBucket};
use crate::repositories::analytics::requests::{
    BreakdownRow, FacetValue, RequestFilter, RequestKpis, RequestPage, RequestRow, RequestSortSpec,
};
use crate::util::time_range::{
    TimeRange, TimeRangePreset, TimeRangeQuery, parse_time_range, preset_to_range,
};

use super::RequestsQuery;
use super::context::RequestsTab;
use crate::repositories::AdminRepositories;

pub(super) async fn resolve_range(
    repos: &AdminRepositories,
    query: &RequestsQuery,
) -> (TimeRange, Option<&'static str>) {
    let user_picked_range = query.preset.is_some() || (query.from.is_some() && query.to.is_some());
    let initial_range = parse_time_range(&TimeRangeQuery {
        from: query.from.clone(),
        to: query.to.clone(),
        preset: query.preset.clone(),
    });

    if user_picked_range {
        return (initial_range, None);
    }

    let mut chosen = initial_range;
    let mut widened: Option<&'static str> = None;
    for (label, preset) in [
        ("24h", TimeRangePreset::Hours24),
        ("7d", TimeRangePreset::Days7),
        ("30d", TimeRangePreset::Days30),
    ] {
        let candidate = preset_to_range(preset);
        let count = repos
            .analytics
            .count_requests_in_range(candidate)
            .await
            .unwrap_or(0);
        if count > 0 {
            chosen = candidate;
            widened = if label == "24h" { None } else { Some(label) };
            break;
        }
    }
    (chosen, widened)
}

#[derive(Default)]
pub(super) struct RequestsData {
    pub rows: Vec<RequestRow>,
    pub total_count: i64,
    // Why: an empty list and a list that could not be read look identical on
    // the page, and the second one spent a day being read as the first. The
    // view needs to be able to tell them apart.
    pub rows_unavailable: bool,
    pub kpis: RequestKpis,
    pub facets: Vec<FacetValue>,
    pub stats: RequestStats,
    pub hist: Vec<LatencyBucket>,
    pub series: Vec<TimeBucket>,
    pub breakdown: Vec<BreakdownRow>,
}

pub(super) struct RequestsPageQuery<'a> {
    pub tab: RequestsTab,
    pub filter: &'a RequestFilter,
    pub range: TimeRange,
    pub sort: RequestSortSpec,
    pub page_size: i64,
    pub offset: i64,
}

// Why: the KPI strip and the tab bar's count render on every tab, so the paged
// list, the tiles and the filter facets always run; the charts and the rollups
// only run for the tab that shows them.
pub(super) async fn load_requests_data(
    repos: &Arc<AdminRepositories>,
    query: RequestsPageQuery<'_>,
) -> RequestsData {
    let RequestsPageQuery {
        tab,
        filter,
        range,
        sort,
        page_size,
        offset,
    } = query;
    let page = RequestPage {
        sort,
        limit: page_size,
        offset,
    };

    let (paged, stats_res, kpis_res, facets_res) = tokio::join!(
        repos.analytics.list_requests_paged(filter, range, page),
        repos.analytics.get_request_stats(range, &filter.scope),
        repos.analytics.get_request_kpis(filter, range),
        repos.analytics.list_request_facets(range, &filter.scope),
    );

    let rows_unavailable = paged.is_err();
    let (rows, total_count) = paged.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "list_requests_paged failed");
        (Vec::new(), 0)
    });
    let stats = stats_res.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "get_request_stats failed");
        RequestStats::default()
    });
    let kpis = kpis_res.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "get_request_kpis failed");
        RequestKpis::default()
    });

    let mut data = RequestsData {
        rows,
        total_count,
        rows_unavailable,
        kpis,
        facets: unwrap_or_empty(facets_res, "list_request_facets"),
        stats,
        ..RequestsData::default()
    };

    load_tab_data(repos, tab, filter, range, &mut data).await;

    data
}

fn unwrap_or_empty<T, E: std::fmt::Display>(res: Result<Vec<T>, E>, what: &'static str) -> Vec<T> {
    res.unwrap_or_else(|e| {
        tracing::warn!(error = %e, query = what, "requests page query failed");
        Vec::new()
    })
}

async fn load_tab_data(
    repos: &AdminRepositories,
    tab: RequestsTab,
    filter: &RequestFilter,
    range: TimeRange,
    data: &mut RequestsData,
) {
    match tab {
        RequestsTab::Overview => {
            let (hist_res, series_res) = tokio::join!(
                repos.analytics.list_latency_histogram(range, &filter.scope),
                repos
                    .analytics
                    .list_request_timeseries(range, &filter.scope),
            );
            data.hist = unwrap_or_empty(hist_res, "list_latency_histogram");
            data.series = unwrap_or_empty(series_res, "list_request_timeseries");
        },
        RequestsTab::Models => {
            data.breakdown = unwrap_or_empty(
                repos
                    .analytics
                    .list_requests_by_model(range, &filter.scope)
                    .await,
                "list_requests_by_model",
            );
        },
        RequestsTab::Providers => {
            data.breakdown = unwrap_or_empty(
                repos
                    .analytics
                    .list_requests_by_provider(range, &filter.scope)
                    .await,
                "list_requests_by_provider",
            );
        },
        RequestsTab::Status => {
            data.breakdown = unwrap_or_empty(
                repos
                    .analytics
                    .list_requests_by_status(range, &filter.scope)
                    .await,
                "list_requests_by_status",
            );
        },
        RequestsTab::Log => {},
    }
}
