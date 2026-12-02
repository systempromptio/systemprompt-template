//! Per-tab loaders for the group detail page.
//!
//! Only the active tab's data is fetched. The counts on the tab labels are the
//! exception — they are three cheap reads that must be right on every tab, or
//! the strip would advertise an empty tab as full.

use crate::env::AdminEnv;
use crate::error::AdminResult;


use crate::repositories;
use crate::services::marketplaces::load_marketplaces;
use crate::types::groups::{GroupAdMappingRow, MemberRow};

use crate::ids::GroupId;
use crate::repositories::people_usage::breakdown::{LinkedScopeRow, ModelUsageRow};
use crate::repositories::people_usage::{
    DEFAULT_WINDOW_DAYS, LEADERBOARD_LIMIT, MemberUsageRow, ScopeUsageRow,
};
use crate::repositories::scope::{Attribution, ScopeQuery, ScopeTarget};

use super::super::types::{AccessSectionView, UserOptionView};
use super::tabs::TabCounts;
use crate::repositories::AdminRepositories;

pub(super) struct MembersData {
    pub rows: Vec<MemberRow>,
    pub usage: std::collections::HashMap<String, MemberUsageRow>,
    pub active: std::collections::HashSet<String>,
    pub addable: Vec<UserOptionView>,
}

pub(super) struct UsageTabData {
    pub models: Vec<ModelUsageRow>,
    pub daily: Vec<i64>,
    pub skills: Vec<(String, i64)>,
    #[cfg(feature = "mcp")]
    pub tools: Vec<(String, i64)>,
    pub leaderboard: Vec<MemberUsageRow>,
}

pub(super) async fn load_counts(repos: &AdminRepositories, group_id: &GroupId) -> TabCounts {
    let q = member_query(group_id);
    let (members, projects, mappings) = tokio::join!(
        repos.groups.list_group_members(group_id),
        repos.people_usage.list_linked_scopes(&q),
        repos.groups.list_group_ad_mappings(group_id),
    );
    TabCounts {
        members: members.map(|m| m.len() as i64).unwrap_or_default(),
        projects: projects.map(|p| p.len() as i64).unwrap_or_default(),
        mappings: mappings.map(|m| m.len() as i64).unwrap_or_default(),
    }
}

// Why: "who is in this group" is full membership — a person in two groups is
// in both — so every listing and breakdown binds this. It deliberately
// overlaps with the other groups, and the screens that use it say so.
const fn member_query(group_id: &GroupId) -> ScopeQuery<'_> {
    ScopeQuery::new(
        ScopeTarget::Group(group_id),
        Attribution::Member,
        DEFAULT_WINDOW_DAYS,
    )
}

// Why: every headline total is exclusive, so this group's figures are its
// slice of an instance the group totals partition. Reading a member-attributed
// total beside the other groups' would double-count anyone in two of them and
// leave a KPI row that adds up to more than the estate spent.
const fn exclusive_query(group_id: &GroupId) -> ScopeQuery<'_> {
    ScopeQuery::new(
        ScopeTarget::Group(group_id),
        Attribution::Exclusive,
        DEFAULT_WINDOW_DAYS,
    )
}

pub(super) async fn load_usage(
    repos: &AdminRepositories,
    group_id: &GroupId,
) -> AdminResult<ScopeUsageRow> {
    let q = exclusive_query(group_id);
    Ok(repos.people_usage.get_scope_usage(&q).await?)
}

pub(super) async fn load_usage_tab(
    repos: &AdminRepositories,
    group_id: &GroupId,
) -> AdminResult<UsageTabData> {
    let q = member_query(group_id);
    let (models, daily, skills, members) = tokio::join!(
        repos
            .people_usage
            .list_scope_top_models(&q, LEADERBOARD_LIMIT),
        repos.people_usage.list_daily_requests(&q),
        repos
            .people_usage
            .list_scope_top_skills(&q, LEADERBOARD_LIMIT),
        repos.people_usage.list_member_usage(&q),
    );
    let mut leaderboard: Vec<MemberUsageRow> = members?.into_values().collect();
    leaderboard.sort_by(|a, b| {
        b.cost_microdollars
            .cmp(&a.cost_microdollars)
            .then_with(|| b.requests.cmp(&a.requests))
    });
    leaderboard.truncate(LEADERBOARD_LIMIT as usize);
    let models = models?;
    let daily = daily?.into_iter().map(|d| d.requests).collect();
    let skills = skills?
        .into_iter()
        .map(|s| (s.skill, s.invocations))
        .collect();
    #[cfg(feature = "mcp")]
    let tools = repos
        .people_usage
        .list_scope_top_tools(&q, LEADERBOARD_LIMIT)
        .await?
        .into_iter()
        .map(|t| {
            (
                format!("{} · {}", t.server_name, t.tool_name),
                t.invocations,
            )
        })
        .collect();
    Ok(UsageTabData {
        models,
        daily,
        skills,
        #[cfg(feature = "mcp")]
        tools,
        leaderboard,
    })
}

pub(super) async fn load_members(
    repos: &AdminRepositories,
    group_id: &GroupId,
    can_manage: bool,
) -> AdminResult<MembersData> {
    let rows = repos.groups.list_group_members(group_id).await?;
    let q = member_query(group_id);
    let usage = repos.people_usage.list_member_usage(&q).await?;
    let active = load_enabled_user_ids(repos).await?;
    let addable = if can_manage {
        load_addable_users(repos, &rows).await?
    } else {
        Vec::new()
    };
    Ok(MembersData {
        rows,
        usage,
        active,
        addable,
    })
}

async fn load_enabled_user_ids(
    repos: &AdminRepositories,
) -> AdminResult<std::collections::HashSet<String>> {
    Ok(repos.users.get_active_user_ids().await?)
}

// Why: Candidates for the Add member dialog: every account not already in the
// group. Rendered server-side as `<option>` rows so the dialog needs no
// search endpoint of its own.
async fn load_addable_users(
    repos: &AdminRepositories,
    members: &[MemberRow],
) -> AdminResult<Vec<UserOptionView>> {
    let existing: std::collections::HashSet<&str> =
        members.iter().map(|m| m.user_id.as_str()).collect();
    crate::handlers::ssr::people_view::addable_user_options(repos, &existing).await
}

pub(super) async fn load_projects(
    repos: &AdminRepositories,
    group_id: &GroupId,
) -> AdminResult<Vec<LinkedScopeRow>> {
    Ok(repos
        .people_usage
        .list_linked_scopes(&member_query(group_id))
        .await?)
}

pub(super) async fn load_mappings(
    repos: &AdminRepositories,
    group_id: &GroupId,
) -> AdminResult<Vec<GroupAdMappingRow>> {
    Ok(repos.groups.list_group_ad_mappings(group_id).await?)
}

// Why: The Access tab: every catalog entity resolved for a subject holding only
// this group's membership, plus the group's own rules so the toggles can
// show `inherit` where no rule of its own exists.
pub(super) async fn load_access(
    env: &AdminEnv,
    repos: &AdminRepositories,
    group_id: &GroupId,
) -> AdminResult<Vec<AccessSectionView>> {
    let services_path = crate::handlers::shared::get_services_path(env);
    let mut sections = crate::handlers::access_control::build_matrix_sections(env, &services_path);
    if !sections.iter().any(|(kind, _, _)| kind == "marketplace") {
        let rows: Vec<(String, String, Option<String>)> = load_marketplaces(env)
            .into_iter()
            .map(|m| (m.id.to_string(), m.name, Some(m.description)))
            .collect();
        sections.insert(
            0,
            ("marketplace".to_owned(), "Marketplaces".to_owned(), rows),
        );
    }

    let subject = repositories::users::access_control::group_subject(group_id.as_str());
    let resolved = repos
        .users
        .resolve_subject_matrix(env, &subject, sections)
        .await?;

    let own_rules = repos.users.list_all_rules().await?;

    Ok(super::view::access_sections(resolved, &own_rules, group_id))
}
