//! REQ-038 Provider No-Train / No-Retain Policy Enforcement — "Policy can
//! prevent classified requests from being routed to providers that do not
//! satisfy the configured no-train/no-retain contractual requirement."
//!
//! Mirrors the residency evidence for the `no_retain` flag, and additionally
//! proves the model-level override: a model's own `governance:` block beats
//! the provider default on every deployment of that model, which is what
//! route validation and dispatch both consult.

use systemprompt::manifest::services::catalog::CatalogError;

use crate::support::{Provider, catalog, resolve, services_yaml};

const ROUTE: &str =
    "    - id: no-retain\n      models: classified-*\n      requires: { no_retain: true }\n";

fn yaml(provider_governance: &str, models: &str, deployments: &str, routes: &str) -> String {
    services_yaml(
        &[Provider {
            name: "retaining-provider",
            wire: "anthropic",
            governance: provider_governance,
        }],
        models,
        deployments,
        routes,
    )
}

#[test]
fn a_no_retain_route_over_a_retaining_provider_fails_validation() {
    match resolve(&yaml(
        "{}",
        "  classified-fast: { clients: [claude] }\n",
        "  classified-fast: [retaining-provider/api]\n",
        ROUTE,
    )) {
        Err(CatalogError::RouteGovernanceUnsatisfied {
            route,
            model,
            requirements,
            ..
        }) => {
            assert_eq!(route.as_str(), "no-retain");
            assert_eq!(model.as_str(), "classified-fast");
            assert_eq!(requirements, "no_retain");
        },
        other => panic!("expected RouteGovernanceUnsatisfied, got {other:?}"),
    }
}

#[test]
fn the_same_route_validates_once_the_provider_contract_declares_no_retain() {
    assert!(
        resolve(&yaml(
            "{ no_retain: true }",
            "  classified-fast: { clients: [claude] }\n",
            "  classified-fast: [retaining-provider/api]\n",
            ROUTE,
        ))
        .is_ok(),
        "a no-retain provider satisfies the no-retain route requirement"
    );
}

#[test]
fn a_model_level_governance_block_overrides_the_provider_default() {
    let catalog = catalog(&yaml(
        "{}",
        "  covered-model: { clients: [claude], governance: { no_retain: true } }\n  uncovered-model: { clients: [claude] }\n",
        "  covered-model: [retaining-provider/api]\n  uncovered-model: [retaining-provider/api]\n",
        "    []\n",
    ));

    assert!(
        catalog.deployments("covered-model")[0].governance.no_retain,
        "the model's own declaration wins over the provider default"
    );
    assert!(
        !catalog.deployments("uncovered-model")[0].governance.no_retain,
        "a model without its own block inherits the provider default"
    );
}

#[test]
fn validation_honours_the_model_level_override() {
    assert!(
        resolve(&yaml(
            "{}",
            "  classified-covered: { clients: [claude], governance: { no_retain: true } }\n",
            "  classified-covered: [retaining-provider/api]\n",
            ROUTE,
        ))
        .is_ok(),
        "the only reachable model declares no_retain itself, so the route validates \
         even though the provider default does not"
    );
}
