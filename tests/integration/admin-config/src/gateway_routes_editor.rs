//! Dashboard route edits are durable only when the database and boot YAML
//! agree. A posted route is core's complete route, so an update stores exactly
//! what was posted and the regenerated file carries it in dispatch order.

use systemprompt::identifiers::ModelId;
use systemprompt::manifest::services::catalog::EndpointRef;
use systemprompt::manifest::services::{ModelGlobs, RouteDeployment, RouteRequirements};
use systemprompt_web_admin::repositories::gateway_routes::editor::{
    create_route_entry, delete_route_at, reorder_route_positions, update_route_at,
};
use systemprompt_web_admin::repositories::gateway_routes::rows::list_gateway_routes;
use systemprompt_web_admin::types::GatewayRouteView;

use crate::tempdb::TempDb;

fn route(id: &str, pattern: &str) -> GatewayRouteView {
    GatewayRouteView {
        label: Some(format!("Route {id}")),
        description: Some("initial description".into()),
        models: ModelGlobs(vec![pattern.to_owned()]),
        requires: Some(RouteRequirements {
            european: true,
            no_retain: false,
        }),
        deployments: vec![
            RouteDeployment::Endpoint(EndpointRef::new("anthropic", "api")),
            RouteDeployment::Endpoint(EndpointRef::new("vertex", "global")),
        ],
        context_fallbacks: vec![ModelId::new("claude-long")],
        ..GatewayRouteView::new(id)
    }
}

#[tokio::test]
async fn route_editor_stores_the_posted_route_and_regenerates_dispatch_order() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    // The extension seed is not part of this editor scenario; a clean route
    // list makes the positional API assertions describe the rows we own.
    sqlx::query("DELETE FROM gateway_routes")
        .execute(&*db.pool)
        .await
        .expect("clear seeded routes");
    let dir = tempfile::tempdir().expect("gateway dir");
    let gateway = dir.path().join("gateway.yaml");
    std::fs::write(&gateway, "gateway:\n  enabled: true\n  routes: []\n").expect("gateway fixture");

    assert_eq!(
        create_route_entry(&db.pool, &gateway, &route("primary", "claude-*"))
            .await
            .expect("create primary"),
        0
    );
    let mut edited = route("primary", "claude-updated-*");
    edited.description = Some("edited from dashboard".into());
    edited.requires = None;
    edited.deployments.truncate(1);
    update_route_at(&db.pool, &gateway, 0, &edited)
        .await
        .expect("save the edited route");

    assert!(
        create_route_entry(&db.pool, &gateway, &route("primary", "gpt-*"))
            .await
            .is_err(),
        "a second route under an existing id is refused"
    );
    create_route_entry(&db.pool, &gateway, &route("secondary", "gpt-*"))
        .await
        .expect("create secondary");
    reorder_route_positions(&db.pool, &gateway, &[1, 0])
        .await
        .expect("reorder routes");
    let rows = list_gateway_routes(&db.pool).await.expect("read routes");
    assert_eq!(
        rows.iter().map(|r| r.route.id.as_str()).collect::<Vec<_>>(),
        ["secondary", "primary"]
    );
    let primary = rows
        .iter()
        .find(|r| r.route.id.as_str() == "primary")
        .expect("primary row");
    assert_eq!(
        primary.route.description.as_deref(),
        Some("edited from dashboard")
    );
    assert_eq!(primary.route.models, edited.models);
    assert_eq!(primary.route.requires.is_none(), edited.requires.is_none());
    assert_eq!(primary.route.deployments, edited.deployments);
    assert_eq!(primary.route.context_fallbacks, edited.context_fallbacks);
    let rendered = std::fs::read_to_string(&gateway).expect("regenerated gateway");
    assert!(
        rendered.find("secondary").expect("secondary yaml")
            < rendered.find("primary").expect("primary yaml")
    );
    assert!(rendered.contains("claude-updated-*"));

    delete_route_at(&db.pool, &gateway, 0)
        .await
        .expect("delete first route");
    let remaining = list_gateway_routes(&db.pool)
        .await
        .expect("read remaining route");
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].position, 0);
    assert_eq!(remaining[0].route.id.as_str(), "primary");
    db.cleanup().await;
}
