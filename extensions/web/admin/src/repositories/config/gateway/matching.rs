//! Route lookup and glob matching.
//!
//! Matching delegates to core's `ModelGlobs`, the same `*` semantics the
//! gateway applies at request time; a second implementation here would only
//! agree with core's by accident.

use systemprompt::manifest::services::gateway::ModelGlobs;

use crate::types::GatewayRouteView;

#[must_use]
pub fn slugify_pattern(pattern: &str) -> String {
    systemprompt::manifest::services::slugify_pattern(pattern)
}

fn route_matches(route: &GatewayRouteView, model: &str) -> bool {
    route.matches_model(model) || route.aliases(model).is_some()
}

// Why: Best-effort: which route index (if any) would match the given model
// string, first match wins as at dispatch.
#[must_use]
pub fn find_matching_route_index(routes: &[GatewayRouteView], model: &str) -> Option<usize> {
    routes.iter().position(|r| route_matches(r, model))
}

#[must_use]
pub fn find_matching_route<'a>(
    routes: &'a [GatewayRouteView],
    model: &str,
) -> Option<&'a GatewayRouteView> {
    routes.iter().find(|r| route_matches(r, model))
}

#[must_use]
pub fn find_route_index_by_id(routes: &[GatewayRouteView], id: &str) -> Option<usize> {
    routes.iter().position(|r| r.id.as_str() == id)
}

#[must_use]
pub fn glob_match(pattern: &str, value: &str) -> bool {
    ModelGlobs(vec![pattern.to_owned()]).matches(value)
}
