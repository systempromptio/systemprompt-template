//! REQ-020 Model Provider Abstraction — "Applications use a provider-neutral
//! gateway/API so models/providers can be changed without application-layer
//! rewrites."
//!
//! Two providers speaking different wire protocols serve models behind the
//! same external model names; which one serves a name is decided by the
//! model's deployments and any route that pins them, plus the per-deployment
//! `upstream_model` rewrite — all plain configuration. Swapping the provider
//! is therefore a config edit the client never sees — the register's low
//! switching cost, demonstrated at the type level the loader enforces.

use systemprompt::manifest::services::catalog::ModelRequest;
use systemprompt::wire::WireProtocol;

use crate::support::{catalog, provider, services_yaml};

const MODELS: &str = "  claude-large: { clients: [claude] }\n  oss-large: { clients: [openai] }\n";

fn providers() -> Vec<crate::support::Provider<'static>> {
    vec![
        provider("anthropic-upstream", "anthropic"),
        provider("openai-compatible", "openai-chat"),
    ]
}

#[test]
fn the_models_deployment_decides_the_provider() {
    let catalog = catalog(&services_yaml(
        &providers(),
        MODELS,
        "  claude-large: [anthropic-upstream/api]\n  oss-large: [openai-compatible/api]\n",
        "    []\n",
    ));

    let target = catalog
        .resolve(&ModelRequest::new("claude-large"))
        .expect("a claude request resolves");
    let hop = target.primary().expect("one deployment");
    assert_eq!(hop.provider.as_str(), "anthropic-upstream");
    assert!(matches!(hop.wire, WireProtocol::Anthropic));
    assert_eq!(target.route, None, "dispatch needs no route");
}

#[test]
fn a_route_pinning_another_deployment_substitutes_the_provider_without_touching_the_client_name()
{
    let deployments = "  claude-large:\n    - anthropic-upstream/api\n    - { endpoint: openai-compatible/api, upstream_model: oss-large }\n  oss-large: [openai-compatible/api]\n";
    let catalog = catalog(&services_yaml(
        &providers(),
        MODELS,
        deployments,
        "    - id: redirect\n      models: claude-*\n      deployments: [openai-compatible/api]\n",
    ));

    let target = catalog
        .resolve(&ModelRequest::new("claude-large"))
        .expect("the request still resolves");
    assert_eq!(target.requested, "claude-large");
    assert_eq!(target.route.as_ref().map(|r| r.as_str()), Some("redirect"));
    let hop = target.primary().expect("the pinned deployment");
    assert_eq!(
        hop.provider.as_str(),
        "openai-compatible",
        "the route pins the model to the other provider"
    );
    assert!(
        matches!(hop.wire, WireProtocol::OpenAiChat),
        "the substituted provider speaks a different wire protocol entirely"
    );
    assert_eq!(hop.upstream_model, "oss-large");
}

#[test]
fn upstream_model_rewrites_the_name_only_when_declared() {
    let deployments = "  claude-large:\n    - anthropic-upstream/api\n    - { endpoint: openai-compatible/api, upstream_model: oss-large }\n  oss-large: [openai-compatible/api]\n";
    let catalog = catalog(&services_yaml(&providers(), MODELS, deployments, "    []\n"));
    let hops = catalog.deployments("claude-large");

    assert_eq!(
        hops[0].upstream_model, "claude-large",
        "without a rewrite the requested name is forwarded as-is"
    );
    assert_eq!(hops[1].upstream_model, "oss-large");
}
