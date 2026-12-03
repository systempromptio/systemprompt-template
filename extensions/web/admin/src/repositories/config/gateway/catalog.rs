//! The set of gateway routes this deployment vouches for.
//!
//! Every path that writes a `gateway_route` catalog row — the governance
//! bootstrap, the rules.yaml projection it feeds, and the dashboard handlers
//! — derives the set here, from the same resolved catalog the gateway
//! dispatches by, so no two of them can disagree about which ids are real. The
//! routes, models, deployments and providers are services configuration under
//! `services/ai/`, read through the [`ServicesView`] the host hands the
//! extension.

use systemprompt::governance::authz::{EntityKind, RegisteredEntities};
use systemprompt::identifiers::RouteId;
use systemprompt::manifest::services::{ResolvedCatalog, ServicesView};
use systemprompt_web_shared::error::MarketplaceError;

use crate::types::GatewayRouteView;

#[must_use]
pub fn dispatchable_route_ids(catalog: &ResolvedCatalog) -> Vec<String> {
    catalog
        .route_ids()
        .iter()
        .map(RouteId::as_str)
        .map(str::to_owned)
        .collect()
}

// Why: the same routes as `dispatchable_route_ids`, as core resolved them.
// Read views that decide *access* must use this rather than the gateway YAML
// `get_gateway_config` reads, so a grant is always shown against the route
// the gateway actually resolves.
pub fn dispatchable_routes(
    services: &ServicesView,
) -> Result<Vec<GatewayRouteView>, MarketplaceError> {
    services
        .config()
        .gateway_config()
        .ok_or_else(missing_gateway)?;
    Ok(services.catalog.routes().to_vec())
}

// Why: an absent gateway is an error, never an empty list. The per-user
// catalog and the after-the-fact ACL detector both iterate these routes, so
// returning nothing would let them report no violations while checking
// nothing — a governance surface may not fail open and quiet.
fn missing_gateway() -> MarketplaceError {
    MarketplaceError::Internal(
        "no gateway configuration in the services tree — expected a `gateway:` block in \
         services/ai/gateway.yaml"
            .to_owned(),
    )
}

// Why: the routes a client may name directly. A model with no `clients` in
// `services/ai/models.yaml` is a dispatch target only, never something a
// client targets, so a route whose matching models are all unadvertised is
// hidden from a per-user catalog — the same rule `/v1/models` applies. A
// route whose globs match no catalog model passes through: an unknown
// model is a validation problem for the services loader, not a reason for the
// catalog to go quiet.
pub fn client_facing_routes(
    services: &ServicesView,
) -> Result<Vec<GatewayRouteView>, MarketplaceError> {
    Ok(retain_client_facing(
        dispatchable_routes(services)?,
        &services.catalog,
    ))
}

#[must_use]
pub fn retain_client_facing(
    routes: Vec<GatewayRouteView>,
    catalog: &ResolvedCatalog,
) -> Vec<GatewayRouteView> {
    routes
        .into_iter()
        .filter(|route| {
            let mut matched = catalog
                .models()
                .filter(|model| {
                    route.matches_model(model.id.as_str())
                        || route
                            .alias
                            .as_ref()
                            .is_some_and(|alias| alias.model == model.id)
                })
                .peekable();
            matched.peek().is_none() || matched.any(|model| model.is_advertised())
        })
        .collect()
}

// Why: an empty set is a services tree without routes, not a declaration
// that no route exists — enforcing it would reject every route grant in
// rules.yaml. Such a tree enforces nothing, and the boot job likewise leaves
// its catalog untouched.
#[must_use]
pub fn registered_routes(route_ids: &[String]) -> RegisteredEntities {
    if route_ids.is_empty() {
        RegisteredEntities::default()
    } else {
        RegisteredEntities::new().with_kind(EntityKind::GatewayRoute, route_ids.iter().cloned())
    }
}

#[must_use]
pub fn registered_routes_of(catalog: &ResolvedCatalog) -> RegisteredEntities {
    registered_routes(&dispatchable_route_ids(catalog))
}
