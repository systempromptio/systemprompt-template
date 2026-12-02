//! Assembly of the whole page context from the loaded data and the query.
//!
//! Every tab's view builder is called here, so the template is handed one
//! fully-formed struct and branches on booleans rather than deciding anything
//! itself. Split from `mod.rs` at the 300-line ceiling.

use crate::handlers::ssr::format::format_cost;
use crate::handlers::ssr::types::TabLinkView;
use crate::repositories::analytics::site::leaderboards::LeaderboardSort;
use crate::repositories::analytics::site::series::SeriesBucket;
use crate::repositories::scope::Attribution;
use crate::util::time_range::TimeRange;

use super::context::{
    AnalyticsDashboardContext, CostTabView, Crumb, DashboardTab, FiltersView, ModelsTabView,
    SessionsTabView,
};
#[cfg(feature = "mcp")]
use super::context::{SkillsTabView, ToolsTabView};
use super::data::AnalyticsDashboardData;
use super::{
    AnalyticsDashboardQuery, BASE_URL, tab_cost, tab_models, tab_sessions, urls, view, view_code,
    view_models, view_spend, view_tables,
};
#[cfg(feature = "mcp")]
use super::{tab_skills, tab_tools};

pub(super) fn sort_links(query: &AnalyticsDashboardQuery) -> Vec<TabLinkView> {
    [
        ("Requests", "requests"),
        ("Cost", "cost"),
        ("Tokens", "tokens"),
        ("Last active", "last_active"),
    ]
    .into_iter()
    .map(|(label, key)| TabLinkView {
        label,
        href: urls::sort_url(query, key),
        is_active: LeaderboardSort::from_sort_param(query.sort.as_deref())
            == LeaderboardSort::from_sort_param(Some(key)),
        ..TabLinkView::default()
    })
    .collect()
}

pub(super) struct PageInput<'a> {
    pub query: &'a AnalyticsDashboardQuery,
    pub tab: DashboardTab,
    pub range: TimeRange,
    pub bucket: SeriesBucket,
    pub page: i64,
    pub filters: FiltersView,
    pub fetched: &'a AnalyticsDashboardData,
    pub slo_ms: i32,
}

struct TabViews {
    models: ModelsTabView,
    #[cfg(feature = "mcp")]
    skills: SkillsTabView,
    #[cfg(feature = "mcp")]
    tools: ToolsTabView,
    sessions: SessionsTabView,
    cost: CostTabView,
}

fn tab_views(
    fetched: &AnalyticsDashboardData,
    query: &AnalyticsDashboardQuery,
    page: i64,
) -> TabViews {
    TabViews {
        models: tab_models::models_tab(&fetched.tabs.models, &fetched.tabs.redirects, query),
        #[cfg(feature = "mcp")]
        skills: tab_skills::skills_tab(
            &tab_skills::SkillsInput {
                rows: &fetched.tabs.skills,
                total_rows: fetched.tabs.skills_total,
                totals: fetched.tabs.skill_totals,
                page,
            },
            query,
        ),
        #[cfg(feature = "mcp")]
        tools: tab_tools::tools_tab(
            &fetched.tabs.tool_servers,
            &fetched.tabs.tools,
            fetched.tabs.tools_total,
            (page, query),
        ),
        sessions: tab_sessions::sessions_tab(
            &tab_sessions::SessionsInput {
                rows: &fetched.tabs.sessions,
                total_rows: fetched.tabs.sessions_total,
                ratings: fetched.tabs.session_ratings,
                page,
            },
            query,
        ),
        cost: tab_cost::cost_tab(
            &tab_cost::CostInput {
                days: &fetched.tabs.cost_days,
                providers: &fetched.tabs.cost_providers,
                models: &fetched.tabs.cost_models,
                containers: &fetched.tabs.cost_containers,
                axis: query.container_axis(),
                is_internal: query.is_internal_audience(),
            },
            query,
        ),
    }
}

fn toolbar_count(fetched: &AnalyticsDashboardData) -> String {
    format!(
        "{} requests · {} · {} active people",
        fetched.kpis.total_requests,
        format_cost(fetched.kpis.total_cost_microdollars),
        fetched.kpis.active_users
    )
}

pub(super) fn page_context(input: PageInput<'_>) -> AnalyticsDashboardContext {
    let PageInput {
        query,
        tab,
        range,
        bucket,
        page,
        filters,
        fetched,
        slo_ms,
    } = input;
    let weekly = bucket == SeriesBucket::Week;

    let leaderboard = view_tables::leaderboard_view(fetched, &range, query, page);
    let chips = urls::active_chips(query);
    let has_active_filters = !chips.is_empty();
    let charts = view_models::overview_charts(fetched, query, weekly);
    let tabs = tab_views(fetched, query, page);

    AnalyticsDashboardContext {
        page: "analytics-dashboard",
        title: "Analytics".to_owned(),
        export: crate::export::ExportView::new(
            export_datasets(tab),
            &urls::preserved_query_string(query, &["tab", "page"]),
        ),
        time_range: view::time_range_view(query, &range),
        tabs: urls::tab_links(tab, query),
        toolbar_count: toolbar_count(fetched),
        breadcrumbs: breadcrumbs(tab),
        is_overview: tab == DashboardTab::Overview,
        is_models: tab == DashboardTab::Models,
        #[cfg(feature = "mcp")]
        is_skills: tab == DashboardTab::Skills,
        #[cfg(feature = "mcp")]
        is_tools: tab == DashboardTab::Tools,
        is_sessions: tab == DashboardTab::Sessions,
        is_cost: tab == DashboardTab::Cost,
        is_member_view: query.attribution() == Attribution::Member,
        attribution_links: urls::attribution_links(
            query,
            query.attribution() == Attribution::Member,
        ),

        filters,
        chips,
        has_active_filters,
        clear_url: urls::clear_url(query),
        base_url: BASE_URL,

        kpis: view::kpi_strip(
            &fetched.kpis,
            &range,
            (tab == DashboardTab::Overview).then_some(fetched.series.as_slice()),
        ),
        volume_chart: charts.volume,
        cost_chart: charts.cost,
        model_pie: charts.model_pie,
        model_cost_chart: charts.model_cost,

        leaderboard,
        permissions: view_tables::permission_stats(&fetched.permissions),

        slo_options: urls::slo_links(query, slo_ms),
        latency_link: "/admin/requests".to_owned(),
        has_anomalies: !fetched.anomalies.is_empty(),
        anomalies: view_spend::anomaly_rows(&fetched.anomalies),
        fast_slow: view_spend::fast_slow(&fetched.latency),
        session_costs: view_spend::session_costs(&fetched.session_costs),
        thinking: view_spend::thinking(&fetched.kpis),

        commit_chart: view_code::commit_chart(&fetched.code_series, &range),
        loc_chart: view_code::loc_chart(&fetched.code_series, &range),
        code_frames: view_code::code_frames(&fetched.code_totals),

        models: tabs.models,
        #[cfg(feature = "mcp")]
        skills: tabs.skills,
        #[cfg(feature = "mcp")]
        tools: tabs.tools,
        sessions: tabs.sessions,
        cost: tabs.cost,
    }
}

// Why: a tab is a view of one page, not a page of its own, so the trail names
// the tab rather than pretending `/admin/analytics?tab=models` is a child
// route. The section root is always reachable from the second crumb.
fn breadcrumbs(tab: DashboardTab) -> Vec<Crumb> {
    let mut crumbs = vec![
        Crumb {
            label: "Admin".to_owned(),
            href: Some("/admin".to_owned()),
        },
        Crumb {
            label: "Analytics".to_owned(),
            href: (tab != DashboardTab::Overview).then(|| BASE_URL.to_owned()),
        },
    ];
    if tab != DashboardTab::Overview {
        crumbs.push(Crumb {
            label: tab_label(tab).to_owned(),
            href: None,
        });
    }
    crumbs
}

const fn tab_label(tab: DashboardTab) -> &'static str {
    match tab {
        DashboardTab::Overview => "Overview",
        DashboardTab::Models => "Models",
        #[cfg(feature = "mcp")]
        DashboardTab::Skills => "Skills",
        #[cfg(feature = "mcp")]
        DashboardTab::Tools => "Tools",
        DashboardTab::Sessions => "Sessions",
        DashboardTab::Cost => "Cost",
    }
}

// Why: the tab decides which tables the export offers, the active tab's
// first, so the dialog opens on the table the reader is looking at.
const fn export_datasets(tab: DashboardTab) -> &'static [&'static str] {
    match tab {
        DashboardTab::Overview | DashboardTab::Models => &["analytics-models"],
        #[cfg(feature = "mcp")]
        DashboardTab::Skills => &["analytics-skills"],
        #[cfg(feature = "mcp")]
        DashboardTab::Tools => &["analytics-tools", "analytics-tool-servers"],
        DashboardTab::Sessions => &["analytics-sessions"],
        DashboardTab::Cost => &[
            "analytics-cost-providers",
            "analytics-cost-days",
            "analytics-cost-containers",
            "report-internal-providers",
            "report-internal-models",
        ],
    }
}
