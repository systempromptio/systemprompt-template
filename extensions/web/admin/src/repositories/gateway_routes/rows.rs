//! `gateway_routes` reads and writes, in dispatch order.

use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::PgPool;

use crate::types::GatewayRouteView;

pub const SOURCE_CODE: &str = "code";
pub const SOURCE_DASHBOARD: &str = "dashboard";

#[derive(Debug, Clone, Serialize)]
pub struct RouteRow {
    pub route: GatewayRouteView,
    pub position: i32,
    pub source: String,
    pub updated_at: DateTime<Utc>,
}

pub async fn list_gateway_routes(pool: &PgPool) -> Result<Vec<RouteRow>, sqlx::Error> {
    let rows = sqlx::query!(
        r"SELECT id, position, route, source, updated_at
            FROM gateway_routes
           ORDER BY position ASC, id ASC"
    )
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|r| {
            // JSON: JSONB column — core's route shape; a row that does not
            // decode is a decode error, not a route read as something else
            let route: GatewayRouteView =
                serde_json::from_value(r.route).map_err(|e| sqlx::Error::ColumnDecode {
                    index: "route".to_owned(),
                    source: Box::new(e),
                })?;
            if route.id.as_str() != r.id {
                return Err(sqlx::Error::ColumnDecode {
                    index: "route".to_owned(),
                    source: format!("route id `{}` is stored under row `{}`", route.id, r.id)
                        .into(),
                });
            }
            Ok(RouteRow {
                route,
                position: r.position,
                source: r.source,
                updated_at: r.updated_at,
            })
        })
        .collect()
}

pub async fn count_gateway_routes(pool: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(r#"SELECT COUNT(*) AS "count!" FROM gateway_routes"#)
        .fetch_one(pool)
        .await
}

// Why: one route to write, keyed on its id.
#[derive(Debug, Clone)]
pub struct RouteWrite<'a> {
    pub route: &'a GatewayRouteView,
    pub position: i32,
    pub source: &'a str,
}

pub async fn upsert_gateway_route(
    pool: &PgPool,
    write: &RouteWrite<'_>,
) -> Result<(), sqlx::Error> {
    // JSON: JSONB column — core's route shape as a JSON object
    let route = serde_json::to_value(write.route).map_err(|e| sqlx::Error::Encode(Box::new(e)))?;
    sqlx::query!(
        r"INSERT INTO gateway_routes (id, position, route, source, updated_at)
          VALUES ($1, $2, $3, $4, NOW())
          ON CONFLICT (id) DO UPDATE
             SET position = EXCLUDED.position,
                 route = EXCLUDED.route,
                 source = EXCLUDED.source,
                 updated_at = NOW()",
        write.route.id.as_str(),
        write.position,
        route,
        write.source,
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn delete_gateway_route(pool: &PgPool, id: &str) -> Result<u64, sqlx::Error> {
    Ok(sqlx::query!("DELETE FROM gateway_routes WHERE id = $1", id)
        .execute(pool)
        .await?
        .rows_affected())
}

pub async fn set_gateway_route_position(
    pool: &PgPool,
    id: &str,
    position: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE gateway_routes SET position = $2, updated_at = NOW() WHERE id = $1",
        id,
        position
    )
    .execute(pool)
    .await?;
    Ok(())
}
