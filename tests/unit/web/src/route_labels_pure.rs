#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "test code: panics are the assertion mechanism"
)]

//! The route and provider labels every console page names a route by.
//!
//! A declared label wins; without one the label is derived from the route's
//! models and the display name of the provider that serves them, and the id
//! never leaks into a label on its own.

use systemprompt_web_admin::repositories::config::gateway::{
    derive_provider_label, derive_route_label, get_route_labels,
};
use systemprompt_web_shared::HostContext;
use template_test_common::{TestHost, write_services_tree};

const CATALOG: &[(&str, &str)] = &[
    (
        "ai/credentials.yaml",
        "credentials:\n  anthropic: { kind: platform, secret: anthropic }\n  vertex: { kind: platform, secret: vertex }\n",
    ),
    (
        "ai/providers.yaml",
        "providers:\n  anthropic:\n    credential: anthropic\n    display_name: Anthropic\n    endpoints:\n      api: { wire: anthropic, url: \"https://api.anthropic.com/v1\" }\n  vertex:\n    credential: vertex\n    display_name: Google Vertex AI\n    endpoints:\n      global: { wire: anthropic, url: \"https://vertex.test/v1\" }\n  blank:\n    credential: vertex\n    display_name: \"  \"\n    endpoints:\n      api: { wire: anthropic, url: \"https://blank.test/v1\" }\n",
    ),
    (
        "ai/models.yaml",
        "models:\n  claude-sonnet:\n    clients: [claude]\n    limits: { context_window: 200000, max_output_tokens: 8192 }\n    pricing: { input_per_million: 3.0, output_per_million: 15.0, cache_read_per_million: 0.3 }\n",
    ),
    (
        "ai/deployments.yaml",
        "deployments:\n  claude-sonnet: [anthropic/api, vertex/global]\n",
    ),
    (
        "ai/gateway.yaml",
        "gateway:\n  enabled: true\n  routes:\n  - id: claude\n    label: Claude (Anthropic)\n    description: Every claude-* request.\n    models: claude-*\n  - id: catch-all\n    models: '*'\n  default_model: claude-sonnet\n",
    ),
];

fn host() -> (tempfile::TempDir, HostContext) {
    let dir = tempfile::tempdir().expect("services tree");
    write_services_tree(dir.path(), CATALOG);
    let host = TestHost::new(dir.path()).build();
    (dir, host)
}

#[test]
fn provider_label_prefers_display_name_then_known_spelling_then_title_case() {
    let (_dir, host) = host();
    let catalog = &host.services_view().catalog;
    assert_eq!(
        derive_provider_label("vertex", catalog.provider("vertex")),
        "Google Vertex AI"
    );
    assert_eq!(
        derive_provider_label("vertex", catalog.provider("blank")),
        "Vertex AI"
    );
    assert_eq!(
        derive_provider_label("openai-responses", None),
        "OpenAI (Responses)"
    );
    assert_eq!(derive_provider_label("my-lab.host", None), "My Lab Host");
}

#[test]
fn route_label_reads_the_pattern_as_a_model_family() {
    assert_eq!(
        derive_route_label("claude-*", "Anthropic"),
        "Claude models · Anthropic"
    );
    assert_eq!(
        derive_route_label("*", "Anthropic"),
        "Everything else · Anthropic"
    );
    assert_eq!(derive_route_label("o4-mini", "OpenAI"), "O4 Mini · OpenAI");
    assert_eq!(
        derive_route_label("openai.gpt-oss-*", "Vertex AI MaaS"),
        "Openai Gpt Oss models · Vertex AI MaaS"
    );
}

#[test]
fn declared_label_wins_and_catch_all_is_labelled() {
    let (_dir, host) = host();
    let labels = get_route_labels(host.services_view()).expect("labels resolve");
    let claude = labels.find("claude").expect("claude route");
    assert_eq!(claude.label, "Claude (Anthropic)");
    assert!(claude.declared_name);
    assert_eq!(claude.subtitle(), "claude-* → Anthropic");
    assert_eq!(
        claude.fallback.as_deref(),
        Some("Google Vertex AI"),
        "the second deployment is named as the fallback"
    );
    assert_eq!(
        claude.description.as_deref(),
        Some("Every claude-* request.")
    );
    let catch_all = labels.find("catch-all").expect("catch-all route");
    assert_eq!(catch_all.label, "Everything else · Anthropic");
    assert!(!catch_all.declared_name);
    assert_eq!(labels.label_of("no-such-route"), "no-such-route");
    assert_eq!(
        labels.find_provider("anthropic").map(|p| p.label.as_str()),
        Some("Anthropic")
    );
    assert!(
        labels
            .find_provider("blank")
            .is_some_and(|p| !p.advertised && p.surface == "backend"),
        "a provider that serves no advertised model is a backend target"
    );
}
