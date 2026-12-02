//! The `/admin/gateway` editor's writes: create, update, delete and reorder,
//! addressed by position as the page addresses them.
//!
//! Every write lands in `gateway_routes` stamped `dashboard`, renumbers the
//! positions so they stay `0..n`, and regenerates the file core boots from.
//! A route the declaration did not give an `id:` is keyed by the id the
//! loader synthesises from its pattern and provider; editing either re-keys
//! the row the way the loader would, so the file and the table agree on
//! what the route is called and the access rules that name it still match.

use std::path::Path;


use super::rows::{RouteRow, RouteWrite, SOURCE_DASHBOARD};
use crate::error::{AdminError, AdminResult};
use crate::repositories::GatewayRoutesRepository;
use crate::repositories::config::gateway::{
    normalise_metadata, synthesize_route_id, validate_route,
};
use crate::types::GatewayRouteView;

impl GatewayRoutesRepository {
    async fn renumber(&self, rows: &[RouteRow]) -> AdminResult<()> {
        for (i, r) in rows.iter().enumerate() {
            let position = i32::try_from(i).unwrap_or(i32::MAX);
            if r.position != position {
                self.set_gateway_route_position(&r.route.id, position)
                    .await?;
            }
        }
        Ok(())
    }

    pub async fn create_route_entry(
        &self,
        gateway_path: &Path,
        route: &GatewayRouteView,
    ) -> AdminResult<usize> {
        validate_route(route)?;
        let mut to_insert = route.clone();
        normalise_metadata(&mut to_insert);
        let explicit_id = !to_insert.id.trim().is_empty();
        if !explicit_id {
            to_insert.id = synthesize_route_id(&to_insert.model_pattern, &to_insert.provider);
        }
        let rows = self.list_gateway_routes().await?;
        if rows.iter().any(|r| r.route.id == to_insert.id) {
            return Err(AdminError::BadRequest(format!(
                "route id `{}` already exists",
                to_insert.id
            )));
        }
        let position = i32::try_from(rows.len()).unwrap_or(i32::MAX);
        self.upsert_gateway_route(&RouteWrite {
            route: &to_insert,
            position,
            explicit_id,
            source: SOURCE_DASHBOARD,
        })
        .await?;
        self.regenerate_gateway_file(gateway_path).await?;
        Ok(rows.len())
    }

    pub async fn update_route_at(
        &self,
        gateway_path: &Path,
        index: usize,
        route: &GatewayRouteView,
    ) -> AdminResult<()> {
        validate_route(route)?;
        let rows = self.list_gateway_routes().await?;
        let existing = at(&rows, index)?;
        let mut merged = route.clone();
        normalise_metadata(&mut merged);
        // Why: an update body that omits the blocks the form does not render
        // must keep them — dropping pricing/when/requires on a save would
        // silently rewrite routing policy.
        let keep = &existing.route;
        merged.pricing = merged.pricing.or_else(|| keep.pricing.clone());
        merged.when = merged.when.or_else(|| keep.when.clone());
        merged.requires = merged.requires.or_else(|| keep.requires.clone());
        // Why: the form renders no failover fields either; a save that omits
        // them must not silently strip a route's fallback.
        if merged.fallbacks.is_empty() {
            merged.fallbacks.clone_from(&keep.fallbacks);
        }
        merged.by_scope = merged.by_scope.or_else(|| keep.by_scope.clone());
        if merged.extra_headers.is_empty() {
            merged.extra_headers = keep.extra_headers.clone();
        }
        let derived = synthesize_route_id(&merged.model_pattern, &merged.provider);
        let body_id = merged.id.trim().to_owned();
        let explicit_id = existing.explicit_id
            || (!body_id.is_empty() && body_id != keep.id && body_id != derived);
        merged.id = if explicit_id && !body_id.is_empty() {
            body_id
        } else if existing.explicit_id {
            keep.id.clone()
        } else {
            derived
        };
        if merged.id != keep.id {
            if rows.iter().any(|r| r.route.id == merged.id) {
                return Err(AdminError::BadRequest(format!(
                    "route id `{}` already exists",
                    merged.id
                )));
            }
            self.delete_gateway_route(&keep.id).await?;
        }
        self.upsert_gateway_route(&RouteWrite {
            route: &merged,
            position: existing.position,
            explicit_id,
            source: SOURCE_DASHBOARD,
        })
        .await?;
        self.regenerate_gateway_file(gateway_path).await?;
        Ok(())
    }

    pub async fn delete_route_at(&self, gateway_path: &Path, index: usize) -> AdminResult<()> {
        let rows = self.list_gateway_routes().await?;
        let target = at(&rows, index)?;
        self.delete_gateway_route(&target.route.id).await?;
        self.renumber(&self.list_gateway_routes().await?).await?;
        self.regenerate_gateway_file(gateway_path).await?;
        Ok(())
    }

    pub async fn reorder_route_positions(
        &self,
        gateway_path: &Path,
        order: &[usize],
    ) -> AdminResult<()> {
        let rows = self.list_gateway_routes().await?;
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
            self.set_gateway_route_position(&rows[i].route.id, position)
                .await?;
        }
        self.regenerate_gateway_file(gateway_path).await?;
        Ok(())
    }
}

fn at(rows: &[RouteRow], index: usize) -> AdminResult<&RouteRow> {
    rows.get(index)
        .ok_or_else(|| AdminError::NotFound("Route not found".to_owned()))
}
