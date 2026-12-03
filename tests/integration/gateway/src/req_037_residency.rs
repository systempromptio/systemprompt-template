//! REQ-037 Data Residency Routing — "Routing rules can enforce that
//! classified workloads remain within the configured jurisdiction/region/
//! sovereign endpoint."
//!
//! A route declaring `requires: { european: true }` refuses to resolve when
//! any deployment it can dispatch lacks a `european` governance declaration,
//! and the same `requires:`/`governance:` blocks round-trip from the YAML the
//! operator writes — so the boot-time check the register asks for is enforced
//! by configuration the operator actually writes.

use systemprompt::manifest::services::catalog::{CatalogError, ProviderConfig};
use systemprompt::manifest::services::{GatewayConfigSpec, ModelGovernance, RouteRequirements};

use crate::support::{Provider, resolve, services_yaml};

fn yaml(governance: &str) -> String {
    services_yaml(
        &[Provider {
            name: "eu-provider",
            wire: "openai-chat",
            governance,
        }],
        "  classified-large: { clients: [openai] }\n",
        "  classified-large: [eu-provider/api]\n",
        "    - id: eu-classified\n      models: classified-*\n      requires: { european: true }\n",
    )
}

#[test]
fn a_european_route_over_a_non_european_provider_fails_validation() {
    match resolve(&yaml("{ european: false }")) {
        Err(CatalogError::RouteGovernanceUnsatisfied {
            route,
            model,
            endpoint,
            requirements,
        }) => {
            assert_eq!(route.as_str(), "eu-classified");
            assert_eq!(model.as_str(), "classified-large");
            assert_eq!(endpoint, "eu-provider/api");
            assert_eq!(requirements, "european");
        },
        other => panic!("expected RouteGovernanceUnsatisfied, got {other:?}"),
    }
}

#[test]
fn the_same_route_validates_once_the_provider_declares_european_residency() {
    assert!(
        resolve(&yaml("{ european: true }")).is_ok(),
        "a european provider satisfies the european route requirement"
    );
}

#[test]
fn unmet_names_exactly_the_missing_residency_guarantee() {
    let requires = RouteRequirements {
        european: true,
        no_retain: false,
    };
    let unmet = requires.unmet(ModelGovernance {
        european: false,
        no_retain: true,
    });
    assert_eq!(unmet, vec!["european"]);
    assert!(
        requires
            .unmet(ModelGovernance {
                european: true,
                no_retain: false,
            })
            .is_empty(),
        "a compliant posture leaves nothing unmet"
    );
}

#[test]
fn residency_blocks_round_trip_from_yaml() {
    let spec: GatewayConfigSpec = serde_yaml::from_str(
        r#"
enabled: false
routes:
  - id: eu-classified
    models: "classified-*"
    requires:
      european: true
"#,
    )
    .expect("the requires block parses from YAML");
    let requires = spec.routes[0]
        .requires
        .expect("the parsed route carries its requirements");
    assert!(requires.european);
    assert!(!requires.no_retain);

    let entry: ProviderConfig = serde_yaml::from_str(
        r#"
credential: eu-provider
endpoints:
  api: { wire: openai-chat, url: "https://eu.example.com/v1" }
governance:
  european: true
"#,
    )
    .expect("the governance block parses from YAML");
    assert!(entry.governance.european);
    assert!(!entry.governance.no_retain);
}
