//! `/admin/groups` — every group, with its membership, entitlement and spend.
//!
//! `unassigned` is a row here like any other. It is derived rather than
//! stored — anyone with no `group_members` row falls into it — and the whole
//! point of the page is that the number next to it is visible rather than
//! implicit, so it is listed and badged, never filtered out.
//!
//! The spend columns are exclusively attributed, so the rows plus the
//! unattributed row at the foot of the table reproduce the instance total.
//! That is the property the page is built around: a group listing whose
//! numbers do not add up to anything cannot answer "where did the money go".

use std::sync::Arc;

use axum::extract::{Extension, Query, State};
use axum::response::Response;
use serde::Deserialize;
use sqlx::PgPool;

use crate::error::{AdminError, AdminHtmlResult};
use crate::repositories;
use crate::templates::AdminTemplateEngine;
use crate::types::{MarketplaceContext, UserContext};

use super::sync_plane::{is_sync_tab, plane_card_by_id, sync_tab};
use super::types::{BreadcrumbView, GroupsPageData, MemberSetChipView, TabLinkView};
use systemprompt_web_shared::HostContext;

mod data;
mod sorting;
mod view;

pub(crate) const UNASSIGNED_GROUP: &str = "unassigned";

#[derive(Debug, Deserialize)]
pub(crate) struct GroupsQuery {
    range: Option<String>,
    sort: Option<String>,
    dir: Option<String>,
    page: Option<i64>,
    source: Option<String>,
    // Why: `tab=sync` renders the groups plane instead of the listing.
    tab: Option<String>,
}

fn tabs(on_sync: bool) -> Vec<TabLinkView> {
    vec![
        TabLinkView {
            slug: "groups",
            label: "Groups",
            href: sorting::BASE_URL.to_owned(),
            is_active: !on_sync,
            count: None,
        },
        sync_tab(sorting::BASE_URL, on_sync),
    ]
}

pub(crate) async fn groups_page(
    Extension(host): Extension<HostContext>,
    Extension(user_ctx): Extension<UserContext>,
    Extension(mkt_ctx): Extension<MarketplaceContext>,
    Extension(engine): Extension<AdminTemplateEngine>,
    State(pool): State<Arc<PgPool>>,
    Query(query): Query<GroupsQuery>,
) -> AdminHtmlResult<Response> {
    if !user_ctx.is_console {
        return Err(AdminError::Forbidden("Admin access required.".to_owned()).into());
    }

    let on_sync = is_sync_tab(query.tab.as_deref());
    let sync = if on_sync {
        plane_card_by_id(&host, &pool, repositories::sync::groups::PLANE_ID, "").await?
    } else {
        None
    };

    let window_days = sorting::window_days(query.range.as_deref());
    let range = query.range.as_deref().unwrap_or("30d").to_owned();
    let sort = sorting::sort_key(query.sort.as_deref());
    let dir = sorting::direction(query.dir.as_deref());

    let source = sorting::source_filter(query.source.as_deref());
    let mut listing = data::load_listing(&host, &pool, window_days).await;
    sorting::apply(&mut listing.rows, sort, dir);

    // Why: the tiles are computed before the source filter is applied. They
    // report the estate, and the whole point of the exclusive split is that
    // they reconcile with it — narrowing them to the rows on screen would give
    // a "Cost" that means something different on every filtered view.
    let range_label = sorting::range_label(window_days);
    let kpis = view::kpis(
        &listing.rows,
        &listing.unattributed,
        listing.unkeyed_people,
        range_label,
    );

    if !source.is_empty() {
        listing.rows.retain(|r| r.source_label == source);
    }
    let total_groups = listing.rows.len() as i64;
    let (rows, pagination) = view::paginate(
        listing.rows,
        query.page.unwrap_or(1),
        view::ListingFacets {
            range: &range,
            sort,
            dir,
            source: &source,
        },
    );

    let data = GroupsPageData {
        export: crate::export::ExportView::single(
            "groups",
            &crate::export::view::query_string(&[("days", Some(&window_days.to_string()))]),
        ),
        page: "groups",
        title: "Groups",
        breadcrumbs: vec![BreadcrumbView::current("Groups")],
        kpis,
        sort_headers: sorting::sort_headers(sort, dir, &range, &source),
        ranges: sorting::range_links(window_days, &source),
        sources: sorting::source_links(&source, &range),
        source_filter: source.clone(),
        range_label,
        toolbar_count: format!("{total_groups} groups · last {range_label}"),
        window_days,
        groups: rows,
        unattributed: listing.unattributed,
        pagination,
        total_groups,
        can_manage: user_ctx.is_admin,
        can_map: user_ctx.is_platform_admin,
        group_options: group_options(&pool).await,
        unkeyed_people: listing.unkeyed_people,
        tabs: tabs(on_sync),
        sync,
    };

    Ok(super::render_typed_page(
        &engine, "groups", &data, &user_ctx, &mkt_ctx,
    ))
}

// Why: the destination select on the header's mapping dialog. Unassigned is
// excluded: it is where people land when no mapping matched, so a directory
// group mapped into it would be a contradiction.
async fn group_options(pool: &PgPool) -> Vec<MemberSetChipView> {
    repositories::groups::crud::list_groups(pool)
        .await
        .inspect_err(|e| tracing::warn!(error = %e, "group option list failed"))
        .unwrap_or_default()
        .into_iter()
        .filter(|g| g.id != UNASSIGNED_GROUP)
        .map(|g| MemberSetChipView {
            id: g.id.as_str().to_owned(),
            label: g.name,
        })
        .collect()
}
