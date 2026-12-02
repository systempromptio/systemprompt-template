//! Data collection for the five entity tabs.
//!
//! Each tab loads only its own queries, so opening Models never pays for the
//! skill view. Every `Result` collapses into a logged empty default: one
//! failing aggregate must degrade its own table, not take the page down.


use crate::repositories::analytics::site::SiteScope;
use crate::repositories::analytics::site::cost::{
    ContainerAxis, ContainerUsageRow, CostDayRow, SupplierCostRow,
};
use crate::repositories::analytics::site::models::{ModelRedirectRow, ModelStatsRow};
use crate::repositories::analytics::site::sessions::{SessionCostRow, SessionRatingStats};
#[cfg(feature = "mcp")]
use crate::repositories::analytics::site::skills::{SkillStatsRow, SkillTotals};
#[cfg(feature = "mcp")]
use crate::repositories::analytics::site::tools::{ToolServerRow, ToolStatsRow};
use crate::util::time_range::TimeRange;

use super::data::unwrap_or_empty;
use crate::repositories::AdminRepositories;

#[derive(Default)]
pub(super) struct TabData {
    pub models: Vec<ModelStatsRow>,
    pub redirects: Vec<ModelRedirectRow>,
    #[cfg(feature = "mcp")]
    pub skills: Vec<SkillStatsRow>,
    #[cfg(feature = "mcp")]
    pub skills_total: i64,
    #[cfg(feature = "mcp")]
    pub skill_totals: SkillTotals,
    #[cfg(feature = "mcp")]
    pub tool_servers: Vec<ToolServerRow>,
    #[cfg(feature = "mcp")]
    pub tools: Vec<ToolStatsRow>,
    #[cfg(feature = "mcp")]
    pub tools_total: i64,
    pub sessions: Vec<SessionCostRow>,
    pub sessions_total: i64,
    pub session_ratings: SessionRatingStats,
    pub cost_days: Vec<CostDayRow>,
    pub cost_providers: Vec<SupplierCostRow>,
    pub cost_models: Vec<SupplierCostRow>,
    pub cost_containers: Vec<ContainerUsageRow>,
}

pub(super) struct TabPlan<'a> {
    pub scope: &'a SiteScope,
    pub range: TimeRange,
    pub limit: i64,
    pub offset: i64,
    pub axis: ContainerAxis,
}

pub(super) async fn load_models(repos: &AdminRepositories, plan: &TabPlan<'_>) -> TabData {
    let (stats, redirects) = tokio::join!(
        repos.analytics.list_model_stats(plan.range, plan.scope),
        repos.analytics.list_model_redirects(plan.range, plan.scope),
    );
    TabData {
        models: unwrap_or_empty(stats, "list_model_stats"),
        redirects: unwrap_or_empty(redirects, "list_model_redirects"),
        ..TabData::default()
    }
}

#[cfg(feature = "mcp")]
pub(super) async fn load_skills(repos: &AdminRepositories, plan: &TabPlan<'_>) -> TabData {
    let (paged, totals) = tokio::join!(
        repos
            .analytics
            .list_skill_stats(plan.range, plan.scope, plan.limit, plan.offset),
        repos.analytics.get_skill_totals(plan.range, plan.scope),
    );
    let (skills, skills_total) = unwrap_paged(paged, "list_skill_stats");
    TabData {
        skills,
        skills_total,
        skill_totals: totals.unwrap_or_else(|e| {
            tracing::warn!(error = %e, "get_skill_totals failed");
            SkillTotals::default()
        }),
        ..TabData::default()
    }
}

#[cfg(feature = "mcp")]
pub(super) async fn load_tools(repos: &AdminRepositories, plan: &TabPlan<'_>) -> TabData {
    let (servers, paged) = tokio::join!(
        repos.analytics.list_tool_servers(plan.range, plan.scope),
        repos
            .analytics
            .list_tool_stats(plan.range, plan.scope, plan.limit, plan.offset),
    );
    let (tools, tools_total) = unwrap_paged(paged, "list_tool_stats");
    TabData {
        tool_servers: unwrap_or_empty(servers, "list_tool_servers"),
        tools,
        tools_total,
        ..TabData::default()
    }
}

pub(super) async fn load_sessions(repos: &AdminRepositories, plan: &TabPlan<'_>) -> TabData {
    let (paged, ratings) = tokio::join!(
        repos
            .analytics
            .list_session_costs_paged(plan.range, plan.scope, plan.limit, plan.offset),
        repos
            .analytics
            .get_session_rating_stats(plan.range, plan.scope),
    );
    let (sessions, sessions_total) = unwrap_paged(paged, "list_session_costs_paged");
    TabData {
        sessions,
        sessions_total,
        session_ratings: ratings.unwrap_or_else(|e| {
            tracing::warn!(error = %e, "get_session_rating_stats failed");
            SessionRatingStats::default()
        }),
        ..TabData::default()
    }
}

pub(super) async fn load_cost(repos: &AdminRepositories, plan: &TabPlan<'_>) -> TabData {
    let (days, providers, models, containers) = tokio::join!(
        repos
            .analytics
            .list_provider_cost_by_day(plan.range, plan.scope),
        repos.analytics.list_provider_costs(plan.range, plan.scope),
        repos
            .analytics
            .list_model_distribution(plan.range, plan.scope),
        repos
            .analytics
            .list_container_usage(plan.range, plan.scope, plan.axis),
    );
    TabData {
        cost_days: unwrap_or_empty(days, "list_provider_cost_by_day"),
        cost_providers: unwrap_or_empty(providers, "list_provider_costs"),
        // Why: the model split is the same distribution the Overview pie
        // reads, re-labelled as a supplier line rather than queried twice.
        cost_models: unwrap_or_empty(models, "list_model_distribution")
            .into_iter()
            .map(|m| SupplierCostRow {
                label: m.model,
                requests: m.requests,
                tokens: m.tokens,
                cost_microdollars: m.cost_microdollars,
            })
            .collect(),
        cost_containers: unwrap_or_empty(containers, "list_container_usage"),
        ..TabData::default()
    }
}

fn unwrap_paged<T, E: std::fmt::Display>(
    res: Result<(Vec<T>, i64), E>,
    what: &'static str,
) -> (Vec<T>, i64) {
    res.unwrap_or_else(|e| {
        tracing::warn!(error = %e, query = what, "paged dashboard query failed");
        (Vec::new(), 0)
    })
}
