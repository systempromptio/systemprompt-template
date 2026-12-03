//! Declared routes against the rows: missing, orphaned, changed, and the
//! one difference the other planes do not have — order.
//!
//! Order is policy for this plane (the first matching route wins), so two
//! sets with the same routes in a different sequence are not in step. It is
//! reported once, as a single `reordered` line naming both sequences, rather
//! than as a change on every route that moved.

use serde::Serialize;

use super::declared::{DeclaredRoutes, route_fingerprint};
use super::rows::{RouteRow, SOURCE_DASHBOARD};
use crate::types::GatewayRouteView;

#[derive(Debug, Clone, Serialize)]
pub struct ChangedRoute {
    pub id: String,
    pub fields: Vec<String>,
    pub in_code: String,
    pub in_db: String,
    pub dashboard: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct OrphanRoute {
    pub id: String,
    pub summary: String,
    pub dashboard: bool,
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct RouteDrift {
    pub missing_in_db: Vec<String>,
    pub only_in_db: Vec<OrphanRoute>,
    pub changed: Vec<ChangedRoute>,
    // Why: `Some((code order, db order))` when the shared routes disagree on sequence.
    pub reordered: Option<(Vec<String>, Vec<String>)>,
}

impl RouteDrift {
    #[must_use]
    pub const fn is_clean(&self) -> bool {
        self.missing_in_db.is_empty()
            && self.only_in_db.is_empty()
            && self.changed.is_empty()
            && self.reordered.is_none()
    }
}

#[must_use]
pub fn summarise_route(route: &GatewayRouteView) -> String {
    let mut s = match &route.alias {
        Some(alias) => format!("{} → {}", alias.requested, alias.model),
        None => route.models.0.join(", "),
    };
    if let Some(label) = route.label.as_deref().filter(|n| !n.is_empty()) {
        s = format!("{label}: {s}");
    }
    if !route.deployments.is_empty() {
        let endpoints = route
            .deployments
            .iter()
            .map(|d| d.endpoint().to_string())
            .collect::<Vec<_>>()
            .join(", then ");
        s.push_str(&format!(" via {endpoints}"));
    }
    if route.when.is_some() {
        s.push_str(", when");
    }
    if route.requires.is_some() {
        s.push_str(", requires");
    }
    if !route.strategy.is_ordered() {
        s.push_str(", weighted strategy");
    }
    if !route.context_fallbacks.is_empty() {
        s.push_str(&format!(
            ", {} context fallbacks",
            route.context_fallbacks.len()
        ));
    }
    s
}

fn field_json<T: Serialize>(value: &T) -> String {
    // Why: discard-ok: a route field that parsed through core's type
    // serialises; an empty string only reports the field as changed
    serde_json::to_string(value).unwrap_or_default()
}

fn changed_fields(code: &GatewayRouteView, db: &GatewayRouteView) -> Vec<String> {
    let mut out = Vec::new();
    let mut check = |name: &str, differs: bool| {
        if differs {
            out.push(name.to_owned());
        }
    };
    check("label", code.label != db.label);
    check("description", code.description != db.description);
    check("models", code.models != db.models);
    check("when", field_json(&code.when) != field_json(&db.when));
    check("requires", field_json(&code.requires) != field_json(&db.requires));
    check("deployments", code.deployments != db.deployments);
    check("strategy", code.strategy != db.strategy);
    check("context_fallbacks", code.context_fallbacks != db.context_fallbacks);
    check("alias", code.alias != db.alias);
    out
}

#[must_use]
pub fn compute_route_drift(declared: &DeclaredRoutes, rows: &[RouteRow]) -> RouteDrift {
    let mut drift = RouteDrift::default();
    for d in &declared.routes {
        match rows.iter().find(|r| r.route.id == d.route.id) {
            None => drift.missing_in_db.push(d.route.id.as_str().to_owned()),
            Some(row) => {
                if route_fingerprint(&d.route) != route_fingerprint(&row.route) {
                    drift.changed.push(ChangedRoute {
                        id: d.route.id.as_str().to_owned(),
                        fields: changed_fields(&d.route, &row.route),
                        in_code: summarise_route(&d.route),
                        in_db: summarise_route(&row.route),
                        dashboard: row.source == SOURCE_DASHBOARD,
                    });
                }
            },
        }
    }
    for row in rows {
        if declared.find(row.route.id.as_str()).is_none() {
            drift.only_in_db.push(OrphanRoute {
                id: row.route.id.as_str().to_owned(),
                summary: summarise_route(&row.route),
                dashboard: row.source == SOURCE_DASHBOARD,
            });
        }
    }
    let shared = |ids: Vec<String>| -> Vec<String> {
        ids.into_iter()
            .filter(|id| declared.find(id).is_some() && rows.iter().any(|r| r.route.id.as_str() == id))
            .collect()
    };
    let code_order = shared(declared.routes.iter().map(|d| d.route.id.as_str().to_owned()).collect());
    let db_order = shared(rows.iter().map(|r| r.route.id.as_str().to_owned()).collect());
    if code_order != db_order {
        drift.reordered = Some((code_order, db_order));
    }
    drift
}
