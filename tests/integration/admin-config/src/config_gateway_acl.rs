//! `repositories::config::gateway_acl` — the route-scoped wrappers over core's
//! access-control repository.

use systemprompt::governance::authz::{Access, EntityKind, RuleType};
use systemprompt::identifiers::RouteId;

use template_test_common::TempDb;
use template_test_common::seed::{count_rows, insert_acl_entity, unique};

fn route_id(prefix: &str) -> RouteId {
    RouteId::new(unique(prefix))
}

#[tokio::test]
async fn list_rules_for_route_returns_nothing_for_an_unknown_route() {
    let Some(db) = TempDb::create().await else {
        return;
    };

    let rules = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool)
        .config
        .list_rules_for_route(&route_id("route"))
        .await
        .expect("list rules");

    assert!(rules.is_empty());

    db.cleanup().await;
}

#[tokio::test]
async fn upsert_rule_then_list_rules_for_route_round_trips() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let repos = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool);
    let route = route_id("route");
    insert_acl_entity(
        &db.pool,
        EntityKind::GatewayRoute.as_str(),
        route.as_str(),
        false,
    )
    .await;

    let created = repos
        .config
        .upsert_rule(&route, RuleType::ROLE, "admin", Access::Allow)
        .await
        .expect("upsert rule");
    assert_eq!(created.rule_value, "admin");
    assert_eq!(created.access, Access::Allow);

    let rules = repos
        .config
        .list_rules_for_route(&route)
        .await
        .expect("list rules");
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].id, created.id);

    db.cleanup().await;
}

#[tokio::test]
async fn upsert_rule_updates_access_in_place_rather_than_duplicating() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let repos = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool);
    let route = route_id("route");
    insert_acl_entity(
        &db.pool,
        EntityKind::GatewayRoute.as_str(),
        route.as_str(),
        false,
    )
    .await;

    let first = repos
        .config
        .upsert_rule(&route, RuleType::ROLE, "admin", Access::Allow)
        .await
        .expect("first upsert");
    let second = repos
        .config
        .upsert_rule(&route, RuleType::ROLE, "admin", Access::Deny)
        .await
        .expect("second upsert");

    assert_eq!(first.id, second.id, "the unique key is entity + subject");
    assert_eq!(second.access, Access::Deny);
    let rules = repos
        .config
        .list_rules_for_route(&route)
        .await
        .expect("list rules");
    assert_eq!(rules.len(), 1);

    db.cleanup().await;
}

#[tokio::test]
async fn upsert_rule_fails_without_a_catalog_entity() {
    let Some(db) = TempDb::create().await else {
        return;
    };

    let result = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool)
        .config
        .upsert_rule(&route_id("route"), RuleType::ROLE, "admin", Access::Allow)
        .await;

    assert!(
        result.is_err(),
        "a grant with no catalog row would be invisible to the resolver"
    );

    db.cleanup().await;
}

#[tokio::test]
async fn list_rules_bulk_groups_rules_by_route() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let repos = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool);
    let route_a = route_id("route-a");
    let route_b = route_id("route-b");
    let route_absent = route_id("route-c");
    for route in [&route_a, &route_b] {
        insert_acl_entity(
            &db.pool,
            EntityKind::GatewayRoute.as_str(),
            route.as_str(),
            false,
        )
        .await;
    }
    repos
        .config
        .upsert_rule(&route_a, RuleType::ROLE, "admin", Access::Allow)
        .await
        .expect("rule on a");
    repos
        .config
        .upsert_rule(&route_a, RuleType::ROLE, "user", Access::Deny)
        .await
        .expect("second rule on a");
    repos
        .config
        .upsert_rule(&route_b, RuleType::ROLE, "admin", Access::Allow)
        .await
        .expect("rule on b");

    let ids = vec![
        route_a.as_str().to_owned(),
        route_b.as_str().to_owned(),
        route_absent.as_str().to_owned(),
    ];
    let map = repos.config.list_rules_bulk(&ids).await.expect("bulk list");

    assert_eq!(map.get(route_a.as_str()).map(Vec::len), Some(2));
    assert_eq!(map.get(route_b.as_str()).map(Vec::len), Some(1));
    assert_eq!(
        map.get(route_absent.as_str()).map(Vec::len),
        Some(0),
        "every requested route is present, so the caller can index without a fallback"
    );

    db.cleanup().await;
}

#[tokio::test]
async fn delete_rule_reports_whether_a_row_was_removed() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let repos = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool);
    let route = route_id("route");
    insert_acl_entity(
        &db.pool,
        EntityKind::GatewayRoute.as_str(),
        route.as_str(),
        false,
    )
    .await;
    let rule = repos
        .config
        .upsert_rule(&route, RuleType::ROLE, "admin", Access::Allow)
        .await
        .expect("upsert rule");

    let removed = repos
        .config
        .delete_rule(rule.id.as_str())
        .await
        .expect("delete rule");
    let again = repos
        .config
        .delete_rule(rule.id.as_str())
        .await
        .expect("delete again");

    assert!(removed);
    assert!(!again, "a second delete removed nothing");
    assert_eq!(
        count_rows(
            &db.pool,
            "SELECT COUNT(*) FROM access_control_rules WHERE entity_id = $1",
            route.as_str(),
        )
        .await,
        0
    );

    db.cleanup().await;
}

#[tokio::test]
async fn find_entity_returns_none_for_an_unregistered_route() {
    let Some(db) = TempDb::create().await else {
        return;
    };

    let entity = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool)
        .config
        .find_entity(&route_id("route"))
        .await
        .expect("find entity");

    assert!(entity.is_none(), "find_ reports absence as None");

    db.cleanup().await;
}

#[tokio::test]
async fn find_entity_reads_back_default_included() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let route = route_id("route");
    insert_acl_entity(
        &db.pool,
        EntityKind::GatewayRoute.as_str(),
        route.as_str(),
        true,
    )
    .await;

    let entity = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool)
        .config
        .find_entity(&route)
        .await
        .expect("find entity")
        .expect("registered entity");

    assert_eq!(entity.id, route.as_str());
    assert_eq!(entity.kind, EntityKind::GatewayRoute);
    assert!(entity.default_included);

    db.cleanup().await;
}
