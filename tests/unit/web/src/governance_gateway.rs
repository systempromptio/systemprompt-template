#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::needless_pass_by_value,
    clippy::redundant_clone,
    reason = "test code: panics are the assertion mechanism and clones keep fixtures readable"
)]

use systemprompt::identifiers::ModelId;
use systemprompt::manifest::services::{ModelGlobs, RouteAlias};
use systemprompt_web_admin::repositories::config::gateway::{
    create_route, find_matching_route, find_matching_route_index, find_route_index_by_id,
    get_gateway_config, glob_match, reorder_routes, retain_client_facing, slugify_pattern,
    update_route, validate_route,
};
use systemprompt_web_admin::types::GatewayRouteView;
use systemprompt_web_shared::error::MarketplaceError;
use template_test_common::{TestHost, write_services_tree};

const TWO_ROUTE_PROFILE: &str = r"gateway:
  enabled: true
  routes:
    - id: claude
      models: claude-*
    - id: everything
      models: '*'
";

fn route(id: &str, pattern: &str) -> GatewayRouteView {
    GatewayRouteView {
        models: ModelGlobs(vec![pattern.to_owned()]),
        ..GatewayRouteView::new(id)
    }
}

#[test]
fn glob_matches_exact_and_wildcard() {
    assert!(glob_match("*", "anything"));
    assert!(glob_match("claude-*", "claude-sonnet"));
    assert!(!glob_match("claude-*", "gpt-4"));
    assert!(glob_match("gpt-4", "gpt-4"));
    assert!(glob_match("*-latest", "gpt-4-latest"));
}

#[test]
fn first_match_wins() {
    let routes = vec![route("claude-abc123", "claude-*"), route("star-def456", "*")];
    assert_eq!(find_matching_route_index(&routes, "claude-3"), Some(0));
    assert_eq!(find_matching_route_index(&routes, "gpt-4"), Some(1));
    assert_eq!(
        find_matching_route(&routes, "claude-3").map(|r| r.id.as_str()),
        Some("claude-abc123"),
    );
    assert_eq!(find_route_index_by_id(&routes, "star-def456"), Some(1));
}

#[test]
fn an_alias_route_matches_its_requested_id() {
    let alias = GatewayRouteView {
        alias: Some(RouteAlias {
            requested: ModelId::new("claude-haiku-dated"),
            model: ModelId::new("claude-haiku"),
        }),
        ..GatewayRouteView::new("haiku-alias")
    };
    let routes = vec![route("gpt", "gpt-*"), alias];
    assert_eq!(find_matching_route_index(&routes, "claude-haiku-dated"), Some(1));
    assert_eq!(find_matching_route_index(&routes, "claude-haiku"), None);
}

#[test]
fn validate_rejects_a_blank_id_and_a_route_that_matches_nothing() {
    assert!(validate_route(&route("", "*")).is_err());
    assert!(validate_route(&GatewayRouteView::new("nothing")).is_err());
    assert!(validate_route(&route("ok", "*")).is_ok());
}

#[test]
fn slugify_replaces_star_and_non_alnum() {
    assert_eq!(slugify_pattern("*"), "star");
    assert_eq!(slugify_pattern("claude-*"), "claude-star");
    assert_eq!(slugify_pattern("*-latest"), "star-latest");
    assert_eq!(slugify_pattern("GPT-4"), "gpt-4");
    assert_eq!(slugify_pattern("foo.bar/baz"), "foo-bar-baz");
    assert_eq!(slugify_pattern(""), "route");
}

#[test]
fn ids_stable_across_reorder() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("profile.yaml");
    std::fs::write(&path, TWO_ROUTE_PROFILE)?;
    let cfg = get_gateway_config(&path)?;
    let id0 = cfg.routes[0].id.clone();
    let id1 = cfg.routes[1].id.clone();

    reorder_routes(&path, &[1, 0])?;
    let cfg2 = get_gateway_config(&path)?;
    assert_eq!(cfg2.routes[0].id, id1);
    assert_eq!(cfg2.routes[1].id, id0);
    Ok(())
}

#[test]
fn create_route_rejects_duplicate_id() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("profile.yaml");
    std::fs::write(
        &path,
        r"gateway:
  enabled: true
  routes: []
",
    )?;
    let route = route("fixed-id", "claude-*");
    create_route(&path, &route)?;
    assert!(matches!(
        create_route(&path, &route),
        Err(MarketplaceError::BadRequest(_))
    ));
    Ok(())
}

const COMMENTED_PROFILE: &str = r"# Gateway routes - which models a policy route applies to.
# Edit by hand or with: systemprompt admin config gateway ...
gateway:
  enabled: true
  routes:
  - id: claude
    models: claude-*
  - id: hand-written
    models: gpt-*
";

#[test]
fn reading_the_config_never_writes_the_file() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("gateway.yaml");
    std::fs::write(&path, COMMENTED_PROFILE)?;

    let cfg = get_gateway_config(&path)?;
    assert_eq!(cfg.routes.len(), 2);
    assert_eq!(cfg.routes[1].id.as_str(), "hand-written");

    assert_eq!(
        std::fs::read_to_string(&path)?,
        COMMENTED_PROFILE,
        "a read must leave the operator's file byte-identical"
    );
    Ok(())
}

#[test]
fn updating_one_route_changes_only_that_field() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("gateway.yaml");
    std::fs::write(&path, COMMENTED_PROFILE)?;

    let cfg = get_gateway_config(&path)?;
    let mut edited = cfg.routes[0].clone();
    edited.models = ModelGlobs(vec!["claude-opus-*".to_owned()]);
    assert!(update_route(&path, 0, &edited)?);

    let after = std::fs::read_to_string(&path)?;
    assert!(
        after.starts_with("# Gateway routes"),
        "the comment header must survive the write: {after}"
    );
    assert!(
        after.contains("id: hand-written"),
        "a hand-chosen id must survive: {after}"
    );
    let reread = get_gateway_config(&path)?;
    assert_eq!(reread.routes[0].models.0, vec!["claude-opus-*".to_owned()]);
    assert_eq!(reread.routes[1].models.0, vec!["gpt-*".to_owned()]);
    assert!(
        !after.contains("models: claude-*\n"),
        "the edited field changed: {after}"
    );
    Ok(())
}

const ADVERTISED_AND_INTERNAL_CATALOG: &[(&str, &str)] = &[
    (
        "ai/credentials.yaml",
        "credentials:\n  anthropic: { kind: platform, secret: anthropic }\n",
    ),
    (
        "ai/providers.yaml",
        "providers:\n  anthropic:\n    credential: anthropic\n    endpoints:\n      api: { wire: anthropic, url: \"https://api.anthropic.com/v1\" }\n",
    ),
    (
        "ai/models.yaml",
        "models:\n  claude-sonnet:\n    clients: [claude]\n    limits: { context_window: 200000, max_output_tokens: 8192 }\n    pricing: { input_per_million: 3.0, output_per_million: 15.0, cache_read_per_million: 0.3 }\n  internal-judge:\n    limits: { context_window: 200000, max_output_tokens: 8192 }\n    pricing: { input_per_million: 3.0, output_per_million: 15.0, cache_read_per_million: 0.3 }\n",
    ),
    (
        "ai/deployments.yaml",
        "deployments:\n  claude-sonnet: [anthropic/api]\n  internal-judge: [anthropic/api]\n",
    ),
];

#[test]
fn a_route_whose_models_are_all_unadvertised_is_never_client_facing() {
    let dir = tempfile::tempdir().expect("services tree");
    write_services_tree(dir.path(), ADVERTISED_AND_INTERNAL_CATALOG);
    let host = TestHost::new(dir.path()).build();
    let routes = vec![
        route("claude", "claude-*"),
        route("judge", "internal-*"),
        route("unknown", "ghost-*"),
    ];

    let kept = retain_client_facing(routes, &host.services_view().catalog);
    assert_eq!(
        kept.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        vec!["claude", "unknown"],
        "only a route whose matched models are all unadvertised is hidden; one matching no \
         catalog model passes through"
    );
}
