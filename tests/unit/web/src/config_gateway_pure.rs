#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::needless_pass_by_value,
    clippy::redundant_clone,
    reason = "test code: panics are the assertion mechanism and clones keep fixtures readable"
)]

use std::path::{Path, PathBuf};

use systemprompt::identifiers::ModelId;
use systemprompt::manifest::services::catalog::EndpointRef;
use systemprompt::manifest::services::{ModelGlobs, RouteDeployment};
use systemprompt_web_admin::repositories::config::gateway::{
    create_route, delete_route, get_gateway_config, glob_match, reorder_routes, slugify_pattern,
    update_gateway_settings, update_route,
};
use systemprompt_web_admin::types::{GatewayRouteView, UpdateGatewaySettingsRequest};
use systemprompt_web_shared::error::MarketplaceError;

fn profile(dir: &Path, body: &str) -> PathBuf {
    let path = dir.join("profile.yaml");
    std::fs::write(&path, body).expect("write profile");
    path
}

fn route(id: &str, pattern: &str) -> GatewayRouteView {
    GatewayRouteView {
        models: ModelGlobs(vec![pattern.to_owned()]),
        ..GatewayRouteView::new(id)
    }
}

fn models_of(route: &GatewayRouteView) -> Vec<String> {
    route.models.0.clone()
}

#[test]
fn glob_match_enforces_prefix_suffix_and_length() {
    assert!(glob_match("claude-*", "claude-3-latest"));
    assert!(!glob_match("claude-*", "gpt-4o"));
    assert!(glob_match("*sonnet", "claude-sonnet"));
    assert!(!glob_match("*sonnet", "claude-sonnet-4"));
    assert!(glob_match("*", ""));
    assert!(!glob_match("gpt-4", "gpt-4o"));
    assert!(glob_match("gpt-4", "gpt-4"));
}

#[test]
fn slugify_collapses_runs_and_trims_separators() {
    assert_eq!(slugify_pattern("--foo..bar--"), "foo-bar");
    assert_eq!(slugify_pattern("///"), "route");
    assert_eq!(slugify_pattern("**"), "starstar");
    assert_eq!(slugify_pattern("A_B C"), "a-b-c");
}

#[test]
fn create_route_bootstraps_a_missing_gateway_block() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = profile(dir.path(), "name: local\n");
    let index = create_route(&path, &route("claude", "claude-*"))?;
    assert_eq!(index, 0);

    let cfg = get_gateway_config(&path)?;
    assert_eq!(cfg.routes.len(), 1);
    assert_eq!(cfg.routes[0].id.as_str(), "claude");
    assert!(!cfg.enabled, "enabled defaults to false");
    assert_eq!(cfg.auth_scheme, "bearer");
    assert_eq!(cfg.inference_path_prefix, "/v1");
    assert_eq!(cfg.source_path, path.display().to_string());
    Ok(())
}

#[test]
fn create_route_rejects_a_blank_id_or_a_route_that_matches_nothing() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = profile(dir.path(), "gateway:\n  routes: []\n");
    assert!(matches!(
        create_route(&path, &route("   ", "claude-*")),
        Err(MarketplaceError::BadRequest(_))
    ));
    assert!(matches!(
        create_route(&path, &GatewayRouteView::new("empty")),
        Err(MarketplaceError::BadRequest(_))
    ));
    assert!(get_gateway_config(&path)?.routes.is_empty());
    Ok(())
}

#[test]
fn create_route_refuses_a_duplicate_id() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = profile(dir.path(), "gateway:\n  routes: []\n");
    create_route(&path, &route("claude", "claude-*"))?;
    assert!(matches!(
        create_route(&path, &route("claude", "gpt-*")),
        Err(MarketplaceError::BadRequest(_))
    ));
    let cfg = get_gateway_config(&path)?;
    assert_eq!(cfg.routes.len(), 1);
    assert_eq!(models_of(&cfg.routes[0]), vec!["claude-*".to_owned()]);
    Ok(())
}

#[test]
fn pinned_deployments_and_context_fallbacks_survive_a_round_trip() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = profile(dir.path(), "gateway:\n  routes: []\n");
    let mut r = route("cerebras", "claude-*");
    r.deployments = vec![RouteDeployment::Endpoint(EndpointRef::new(
        "cerebras", "default",
    ))];
    r.context_fallbacks = vec![ModelId::new("claude-long")];
    create_route(&path, &r)?;

    let cfg = get_gateway_config(&path)?;
    assert_eq!(cfg.routes[0].deployments, r.deployments);
    assert_eq!(cfg.routes[0].context_fallbacks, r.context_fallbacks);
    Ok(())
}

#[test]
fn a_route_in_a_retired_shape_is_an_error_not_a_silent_drop() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = profile(
        dir.path(),
        "gateway:\n  routes:\n    - id: ok\n      models: ok\n    - model_pattern: broken\n      provider: anthropic\n",
    );
    assert!(
        get_gateway_config(&path).is_err(),
        "a route the loader would refuse is never shown as a shorter list"
    );
    Ok(())
}

#[test]
fn update_route_replaces_in_place_and_reports_out_of_range() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = profile(dir.path(), "gateway:\n  routes: []\n");
    create_route(&path, &route("first", "claude-*"))?;

    assert!(update_route(&path, 0, &route("first", "gpt-*"))?);
    let cfg = get_gateway_config(&path)?;
    assert_eq!(models_of(&cfg.routes[0]), vec!["gpt-*".to_owned()]);

    assert!(
        !update_route(&path, 9, &route("first", "gpt-*"))?,
        "an out-of-range index is a miss, not an error"
    );
    Ok(())
}

#[test]
fn update_route_validates_before_touching_disk() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = profile(dir.path(), "gateway:\n  routes: []\n");
    create_route(&path, &route("first", "claude-*"))?;
    assert!(matches!(
        update_route(&path, 0, &GatewayRouteView::new("first")),
        Err(MarketplaceError::BadRequest(_))
    ));
    assert_eq!(
        models_of(&get_gateway_config(&path)?.routes[0]),
        vec!["claude-*".to_owned()]
    );
    Ok(())
}

#[test]
fn delete_route_removes_by_index() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = profile(dir.path(), "gateway:\n  routes: []\n");
    create_route(&path, &route("a", "a-*"))?;
    create_route(&path, &route("b", "b-*"))?;

    assert!(delete_route(&path, 0)?);
    let cfg = get_gateway_config(&path)?;
    assert_eq!(cfg.routes.len(), 1);
    assert_eq!(cfg.routes[0].id.as_str(), "b");

    assert!(!delete_route(&path, 5)?);
    Ok(())
}

#[test]
fn reorder_rejects_wrong_length_and_non_permutations() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = profile(dir.path(), "gateway:\n  routes: []\n");
    create_route(&path, &route("a", "a-*"))?;
    create_route(&path, &route("b", "b-*"))?;

    assert!(matches!(
        reorder_routes(&path, &[0]),
        Err(MarketplaceError::BadRequest(_))
    ));
    assert!(matches!(
        reorder_routes(&path, &[0, 0]),
        Err(MarketplaceError::BadRequest(_))
    ));
    assert!(matches!(
        reorder_routes(&path, &[0, 7]),
        Err(MarketplaceError::BadRequest(_))
    ));

    let ids: Vec<String> = get_gateway_config(&path)?
        .routes
        .into_iter()
        .map(|r| r.id.as_str().to_owned())
        .collect();
    assert_eq!(ids, vec!["a".to_owned(), "b".to_owned()]);

    reorder_routes(&path, &[1, 0])?;
    let ids: Vec<String> = get_gateway_config(&path)?
        .routes
        .into_iter()
        .map(|r| r.id.as_str().to_owned())
        .collect();
    assert_eq!(ids, vec!["b".to_owned(), "a".to_owned()]);
    Ok(())
}

#[test]
fn update_gateway_settings_writes_each_supplied_field() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = profile(dir.path(), "name: local\n");
    let cfg = update_gateway_settings(
        &path,
        &UpdateGatewaySettingsRequest {
            enabled: Some(true),
            auth_scheme: Some("oauth".to_owned()),
            inference_path_prefix: Some("/api/v2".to_owned()),
        },
    )?;
    assert!(cfg.enabled);
    assert_eq!(cfg.auth_scheme, "oauth");
    assert_eq!(cfg.inference_path_prefix, "/api/v2");

    let unchanged = update_gateway_settings(
        &path,
        &UpdateGatewaySettingsRequest {
            enabled: None,
            auth_scheme: None,
            inference_path_prefix: None,
        },
    )?;
    assert!(unchanged.enabled);
    assert_eq!(unchanged.auth_scheme, "oauth");
    Ok(())
}

#[test]
fn inference_path_prefix_must_be_absolute() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = profile(dir.path(), "gateway:\n  enabled: true\n");
    assert!(matches!(
        update_gateway_settings(
            &path,
            &UpdateGatewaySettingsRequest {
                enabled: None,
                auth_scheme: None,
                inference_path_prefix: Some("v1".to_owned()),
            },
        ),
        Err(MarketplaceError::BadRequest(_))
    ));
    assert_eq!(get_gateway_config(&path)?.inference_path_prefix, "/v1");
    Ok(())
}

#[test]
fn a_non_mapping_profile_root_is_an_internal_error() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = profile(dir.path(), "- just\n- a list\n");
    assert!(matches!(
        create_route(&path, &route("a", "a-*")),
        Err(MarketplaceError::Internal(_))
    ));
    Ok(())
}

#[test]
fn label_and_description_round_trip_and_blank_ones_are_dropped() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = profile(dir.path(), "gateway:\n  routes: []\n");
    let mut r = route("named", "claude-*");
    r.label = Some("Claude (Anthropic)".to_owned());
    r.description = Some("  Every claude-* request.  ".to_owned());
    create_route(&path, &r)?;
    let cfg = get_gateway_config(&path)?;
    assert_eq!(cfg.routes[0].label.as_deref(), Some("Claude (Anthropic)"));
    assert_eq!(
        cfg.routes[0].description.as_deref(),
        Some("Every claude-* request.")
    );
    let text = std::fs::read_to_string(&path)?;
    let label_at = text.find("label: Claude").expect("label written");
    let models_at = text.find("models:").expect("models written");
    assert!(label_at < models_at, "the label is written before the models");

    let mut cleared = cfg.routes[0].clone();
    cleared.label = Some("   ".to_owned());
    cleared.description = None;
    assert!(update_route(&path, 0, &cleared)?);
    let cfg = get_gateway_config(&path)?;
    assert_eq!(cfg.routes[0].label, None);
    assert_eq!(cfg.routes[0].description, None);
    assert!(!std::fs::read_to_string(&path)?.contains("label:"));
    Ok(())
}
