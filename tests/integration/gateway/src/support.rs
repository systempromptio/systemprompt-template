//! Shared builders for the gateway evidence modules: a services catalog
//! (credentials, providers, models, deployments and gateway routes) written as
//! the YAML an operator keeps under `services/ai/`, resolved by the same
//! `ServicesConfig::resolve_catalog` the loader runs at boot.

use systemprompt::manifest::ServicesConfig;
use systemprompt::manifest::services::catalog::{CatalogContext, CatalogError, ResolvedCatalog};

pub(crate) struct Provider<'a> {
    pub name: &'a str,
    pub wire: &'a str,
    pub governance: &'a str,
}

pub(crate) fn provider<'a>(name: &'a str, wire: &'a str) -> Provider<'a> {
    Provider {
        name,
        wire,
        governance: "{}",
    }
}

// `gateway.enabled: false` keeps resolution off the pricing tier, which is
// billing evidence, not the residency/exposure evidence these modules are
// about; route governance is checked regardless of `enabled`.
pub(crate) fn services_yaml(
    providers: &[Provider<'_>],
    models: &str,
    deployments: &str,
    routes: &str,
) -> String {
    let mut credentials = String::from("credentials:\n");
    let mut provider_block = String::from("providers:\n");
    for p in providers {
        credentials.push_str(&format!(
            "  {name}: {{ kind: platform, secret: {name} }}\n",
            name = p.name
        ));
        provider_block.push_str(&format!(
            "  {name}:\n    credential: {name}\n    governance: {governance}\n    endpoints:\n      api: {{ wire: {wire}, url: \"https://{name}.example.com/v1\" }}\n",
            name = p.name,
            wire = p.wire,
            governance = p.governance,
        ));
    }
    format!(
        "{credentials}{provider_block}models:\n{models}deployments:\n{deployments}gateway:\n  enabled: false\n  routes:\n{routes}"
    )
}

pub(crate) fn resolve(yaml: &str) -> Result<ResolvedCatalog, CatalogError> {
    let services: ServicesConfig =
        serde_yaml::from_str(yaml).unwrap_or_else(|e| panic!("services fixture parses: {e}"));
    services.resolve_catalog(&CatalogContext::default())
}

pub(crate) fn catalog(yaml: &str) -> ResolvedCatalog {
    resolve(yaml).unwrap_or_else(|e| panic!("the services fixture resolves: {e}"))
}
