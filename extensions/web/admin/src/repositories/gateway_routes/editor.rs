//! The `/admin/gateway` editor's writes: create, update, delete and reorder,
//! addressed by position as the page addresses them.
//!
//! Every write lands in `gateway_routes` stamped `dashboard`, renumbers the
//! positions so they stay `0..n`, and regenerates the file core boots from.
//! A route body is core's complete route: what the editor posts is what the
//! file carries, validated by core before it is stored.

use std::path::Path;

use sqlx::PgPool;

use super::render::regenerate_gateway_file;
use super::rows::{
    RouteRow, RouteWrite, SOURCE_DASHBOARD, delete_gateway_route, list_gateway_routes,
    set_gateway_route_position, upsert_gateway_route,
};
use crate::error::{AdminError, AdminResult};
use crate::repositories::config::gateway::{normalise_metadata, validate_route};
use crate::types::GatewayRouteView;

async fn renumber(pool: &PgPool, rows: &[RouteRow]) -> AdminResult<()> {
    for (i, r) in rows.iter().enumerate() {
        let position = i32::try_from(i).unwrap_or(i32::MAX);
        if r.position != position {
            set_gateway_route_position(pool, r.route.id.as_str(), position).await?;
        }
    }
    Ok(())
}

fn at(rows: &[RouteRow], index: usize) -> AdminResult<&RouteRow> {
    rows.get(index)
        .ok_or_else(|| AdminError::NotFound("Route not found".to_owned()))
}

pub async fn create_route_entry(
    pool: &PgPool,
    gateway_path: &Path,
    route: &GatewayRouteView,
) -> AdminResult<usize> {
    let mut to_insert = route.clone();
    normalise_metadata(&mut to_insert);
    validate_route(&to_insert)?;
    let rows = list_gateway_routes(pool).await?;
    if rows.iter().any(|r| r.route.id == to_insert.id) {
        return Err(AdminError::BadRequest(format!(
            "route id `{}` already exists",
            to_insert.id
        )));
    }
    let position = i32::try_from(rows.len()).unwrap_or(i32::MAX);
    upsert_gateway_route(
        pool,
        &RouteWrite {
            route: &to_insert,
            position,
            source: SOURCE_DASHBOARD,
        },
    )
    .await?;
    regenerate_gateway_file(pool, gateway_path).await?;
    Ok(rows.len())
}

pub async fn update_route_at(
    pool: &PgPool,
    gateway_path: &Path,
    index: usize,
    route: &GatewayRouteView,
) -> AdminResult<()> {
    let mut merged = route.clone();
    normalise_metadata(&mut merged);
    validate_route(&merged)?;
    let rows = list_gateway_routes(pool).await?;
    let existing = at(&rows, index)?;
    if merged.id != existing.route.id {
        if rows.iter().any(|r| r.route.id == merged.id) {
            return Err(AdminError::BadRequest(format!(
                "route id `{}` already exists",
                merged.id
            )));
        }
        delete_gateway_route(pool, existing.route.id.as_str()).await?;
    }
    upsert_gateway_route(
        pool,
        &RouteWrite {
            route: &merged,
            position: existing.position,
            source: SOURCE_DASHBOARD,
        },
    )
    .await?;
    regenerate_gateway_file(pool, gateway_path).await?;
    Ok(())
}

pub async fn delete_route_at(pool: &PgPool, gateway_path: &Path, index: usize) -> AdminResult<()> {
    let rows = list_gateway_routes(pool).await?;
    let target = at(&rows, index)?;
    delete_gateway_route(pool, target.route.id.as_str()).await?;
    renumber(pool, &list_gateway_routes(pool).await?).await?;
    regenerate_gateway_file(pool, gateway_path).await?;
    Ok(())
}

pub async fn reorder_route_positions(
    pool: &PgPool,
    gateway_path: &Path,
    order: &[usize],
) -> AdminResult<()> {
    let rows = list_gateway_routes(pool).await?;
    let n = rows.len();
    if order.len() != n {
        return Err(AdminError::BadRequest(format!(
            "order has {} entries but there are {n} routes",
            order.len()
        )));
    }
    let mut seen = vec![false; n];
    for &i in order {
        if i >= n || seen[i] {
            return Err(AdminError::BadRequest(
                "order must be a permutation of route indices".to_owned(),
            ));
        }
        seen[i] = true;
    }
    for (position, &i) in order.iter().enumerate() {
        let position = i32::try_from(position).unwrap_or(i32::MAX);
        set_gateway_route_position(pool, rows[i].route.id.as_str(), position).await?;
    }
    regenerate_gateway_file(pool, gateway_path).await?;
    Ok(())
}
