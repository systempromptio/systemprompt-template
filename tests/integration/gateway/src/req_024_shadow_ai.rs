//! REQ-024 Shadow AI Detection & Blocking — "Unauthorized or unmanaged AI use
//! can be detected and, where policy requires, blocked or escalated through
//! the governed platform."
//!
//! The gateway's exposure decision is the catalog: a requested model resolves
//! only when it is a catalog model, or an alias route names a catalog model
//! for it. Anything else is refused as `UnknownModel`, so traffic to an
//! un-governed model cannot pass through the platform. A route's globs narrow
//! policy; they never expose a model the catalog does not declare.

use systemprompt::manifest::services::catalog::{ModelRequest, ResolveError};

use crate::support::{catalog, provider, resolve, services_yaml};

const MODELS: &str = "  governed-model: { clients: [claude] }\n";
const DEPLOYMENTS: &str = "  governed-model: [governed-provider/api]\n";

fn yaml(routes: &str) -> String {
    services_yaml(
        &[provider("governed-provider", "anthropic")],
        MODELS,
        DEPLOYMENTS,
        routes,
    )
}

#[test]
fn an_unlisted_model_is_refused() {
    let catalog = catalog(&yaml("    - id: governed\n      models: governed-*\n"));

    assert!(
        matches!(
            catalog.resolve(&ModelRequest::new("shadow-model")),
            Err(ResolveError::UnknownModel { .. })
        ),
        "a model with no catalog entry is refused"
    );
}

#[test]
fn only_catalog_models_are_exposed_and_a_route_glob_exposes_nothing_more() {
    let catalog = catalog(&yaml("    - id: governed\n      models: governed-*\n"));

    assert!(catalog.resolve(&ModelRequest::new("governed-model")).is_ok());
    assert!(
        matches!(
            catalog.resolve(&ModelRequest::new("governed-anything")),
            Err(ResolveError::UnknownModel { .. })
        ),
        "a route glob that matches a name outside the catalog does not expose it"
    );
}

#[test]
fn an_alias_route_exposes_a_second_name_for_a_catalog_model_only() {
    let catalog = catalog(&yaml(
        "    - id: shadow-alias\n      alias: { requested: shadow-model, model: governed-model }\n",
    ));

    let target = catalog
        .resolve(&ModelRequest::new("shadow-model"))
        .expect("the alias resolves");
    assert_eq!(target.model.id.as_str(), "governed-model");
    assert_eq!(target.route.as_ref().map(|r| r.as_str()), Some("shadow-alias"));
}

#[test]
fn an_alias_onto_a_model_outside_the_catalog_is_refused_at_load() {
    assert!(
        resolve(&yaml(
            "    - id: shadow-alias\n      alias: { requested: shadow-model, model: ungoverned }\n",
        ))
        .is_err(),
        "an alias cannot route traffic to a model the catalog does not govern"
    );
}
