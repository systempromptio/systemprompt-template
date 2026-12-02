//! `/admin/projects/{id}`: the three tabs and everything each one reads.
//!
//! The header tiles are exclusive attribution, so a project's numbers are its
//! own slice of the instance. The members table is the one member-attributed
//! view on the page — a person on two projects appears under both — and it
//! says so above the table rather than leaving the reader to reconcile it.

use std::collections::{HashMap, HashSet};


use crate::repositories::people_usage::breakdown::{LinkedScopeRow, ModelUsageRow};
use crate::repositories::people_usage::{
    DEFAULT_WINDOW_DAYS, DailyRequests, LEADERBOARD_LIMIT, MemberUsageRow, ScopeUsageRow,
};
use crate::repositories::projects::activity::{
    ProjectCommitRow, ProjectSessionRow, SkillEffectivenessRow, ToolHealthRow,
};
use crate::repositories::scope::{Attribution, ScopeQuery, ScopeTarget};
use crate::types::UserContext;
use crate::types::projects::{ProjectMemberRow, ProjectRow};
use systemprompt_web_shared::ProjectId;

use super::super::people_view::{
    MemberContext, MemberInput, chips, mapping_rows, member_rows, or_default,
};
use super::super::types::{
    MemberRowView, ProjectDetailPageData, ProjectMembersTabView, ProjectSettingsTabView,
    UserOptionView,
};
use super::WINDOW_LABEL;
use super::detail_view::{gated_rows, kpis, tabs, usage_tab};
use crate::repositories::AdminRepositories;

// Why: how many rows each detail-page section carries. Deeper questions belong
// on the pages that own them — this page's job is the shape, not the archive.
const SECTION_LIMIT: i64 = 25;

// Why: everything the three tabs read, loaded once so a tab switch is a render.
pub(super) struct DetailData {
    pub(super) usage: ScopeUsageRow,
    pub(super) members: Vec<ProjectMemberRow>,
    pub(super) member_usage: HashMap<String, MemberUsageRow>,
    pub(super) active: HashSet<String>,
    pub(super) addable: Vec<UserOptionView>,
    pub(super) groups: Vec<LinkedScopeRow>,
    pub(super) tool_calls: i64,
    pub(super) tool_success: i64,
    pub(super) skills: Vec<SkillEffectivenessRow>,
}

// Why: the Usage tab's reads, taken only when that tab is the one being drawn.
pub(super) struct ProjectUsageData {
    pub(super) daily: Vec<DailyRequests>,
    pub(super) models: Vec<ModelUsageRow>,
    pub(super) tools: Vec<ToolHealthRow>,
    pub(super) sessions: Vec<ProjectSessionRow>,
    pub(super) commits: Vec<ProjectCommitRow>,
}

const fn exclusive(project_id: &ProjectId) -> ScopeQuery<'_> {
    ScopeQuery::new(
        ScopeTarget::Project(project_id),
        Attribution::Exclusive,
        DEFAULT_WINDOW_DAYS,
    )
}

const fn member_view(project_id: &ProjectId) -> ScopeQuery<'_> {
    ScopeQuery::new(
        ScopeTarget::Project(project_id),
        Attribution::Member,
        DEFAULT_WINDOW_DAYS,
    )
}

pub(super) async fn load(
    repos: &AdminRepositories,
    project_id: &ProjectId,
    user_ctx: &UserContext,
) -> DetailData {
    let q = exclusive(project_id);
    let members_q = member_view(project_id);
    let members = repos
        .projects
        .list_project_members(project_id)
        .await
        .inspect_err(|e| tracing::warn!(error = %e, "project members failed"))
        .unwrap_or_default();

    let (usage, member_usage, groups, tools, skills) = tokio::join!(
        repos.people_usage.get_scope_usage(&q),
        repos.people_usage.list_member_usage(&members_q),
        repos.people_usage.list_linked_scopes(&members_q),
        repos.projects.list_project_tool_health(&q, SECTION_LIMIT),
        repos
            .projects
            .list_project_skill_effectiveness(&q, LEADERBOARD_LIMIT),
    );
    let tools = or_default("project tool health", tools);

    DetailData {
        usage: or_default("project usage", usage),
        member_usage: or_default("project member usage", member_usage),
        groups: or_default("project groups", groups),
        skills: or_default("project skills", skills),
        tool_calls: tools.iter().map(|t| t.calls).sum(),
        tool_success: tools.iter().map(|t| t.calls - t.failures).sum(),
        active: load_active_user_ids(repos).await,
        addable: if user_ctx.is_admin {
            load_addable_users(repos, &members).await
        } else {
            Vec::new()
        },
        members,
    }
}

pub(super) async fn load_usage(
    repos: &AdminRepositories,
    project_id: &ProjectId,
) -> ProjectUsageData {
    let q = exclusive(project_id);
    let (daily, models, tools, sessions, commits) = tokio::join!(
        repos.people_usage.list_daily_requests(&q),
        repos
            .people_usage
            .list_scope_top_models(&q, LEADERBOARD_LIMIT),
        repos.projects.list_project_tool_health(&q, SECTION_LIMIT),
        repos.projects.list_project_sessions(&q, SECTION_LIMIT),
        repos.projects.list_project_commits(&q, SECTION_LIMIT),
    );
    ProjectUsageData {
        daily: or_default("project daily requests", daily),
        models: or_default("project model mix", models),
        tools: or_default("project tool health", tools),
        sessions: or_default("project sessions", sessions),
        commits: or_default("project commits", commits),
    }
}

// Why: only the active tab's reads are loaded — the usage tab's rollups and
// the settings tab's mappings and rules are empty on every other tab.
pub(super) struct TabReads<'a> {
    pub(super) tab: &'a str,
    pub(super) usage: Option<&'a ProjectUsageData>,
    pub(super) mappings: Vec<crate::types::projects::ProjectAdMappingRow>,
    pub(super) rules: &'a [crate::types::access_control::AccessControlRule],
}

pub(super) fn page_data(
    project: &ProjectRow,
    data: &DetailData,
    user_ctx: &UserContext,
    reads: TabReads<'_>,
) -> ProjectDetailPageData {
    let TabReads {
        tab,
        usage,
        mappings,
        rules,
    } = reads;
    let rows = member_views(data, user_ctx);

    ProjectDetailPageData {
        page: "project-detail",
        title: project.name.clone(),
        breadcrumbs: super::breadcrumbs(&project.name),
        tabs: tabs(&project.id, tab),
        active_tab: tab.to_owned(),
        window_label: WINDOW_LABEL.to_owned(),
        kpis: kpis(data, rows.len() as i64),
        group_count: data.groups.len() as i64,
        groups_represented: chips(&data.groups),
        members: (tab == "members").then(|| ProjectMembersTabView {
            count: rows.len() as i64,
            rows,
            addable_users: data.addable.clone(),
        }),
        usage: usage.map(|u| usage_tab(u, &data.skills)),
        settings: (tab == "settings").then(|| ProjectSettingsTabView {
            name: project.name.clone(),
            description: project.description.clone().unwrap_or_default(),
            source: project.source.clone(),
            mapping_count: mappings.len() as i64,
            feeding_groups: mapping_rows(
                mappings.into_iter().map(|m| (m.ad_group, m.source)),
                user_ctx.is_platform_admin,
            ),
            gated_count: rules.len() as i64,
            gated_entities: gated_rows(rules),
            can_map: user_ctx.is_platform_admin,
            can_delete: user_ctx.is_admin,
        }),
        project_id: project.id.clone(),
        project_name: project.name.clone(),
        description: project.description.clone(),
        can_manage: user_ctx.is_admin,
        export: super::export_view(&project.id),
    }
}

pub(super) fn member_views(data: &DetailData, user_ctx: &UserContext) -> Vec<MemberRowView> {
    let inputs: Vec<MemberInput<'_>> = data.members.iter().map(as_member_input).collect();
    member_rows(
        &inputs,
        &MemberContext {
            usage: &data.member_usage,
            active: &data.active,
            can_manage: user_ctx.is_admin,
        },
    )
}

fn as_member_input(row: &ProjectMemberRow) -> MemberInput<'_> {
    MemberInput {
        user_id: row.user_id.as_str(),
        display_name: row.display_name.as_deref(),
        email: row.email.as_deref(),
        sources: &row.sources,
        source_ad_groups: &row.source_ad_groups,
        valid_until: row.valid_until,
    }
}

async fn load_active_user_ids(repos: &AdminRepositories) -> HashSet<String> {
    repos
        .users
        .get_active_user_ids()
        .await
        .inspect_err(|e| tracing::warn!(error = %e, "active user ids failed"))
        .unwrap_or_default()
}

async fn load_addable_users(
    repos: &AdminRepositories,
    members: &[ProjectMemberRow],
) -> Vec<UserOptionView> {
    let existing: HashSet<&str> = members.iter().map(|m| m.user_id.as_str()).collect();
    crate::handlers::ssr::people_view::addable_user_options(repos, &existing).await
}
