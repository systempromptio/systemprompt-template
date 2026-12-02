//! `repositories::config::acl_detect` — the after-the-fact gateway-ACL scan
//! and the decision rows it writes.

use systemprompt_web_admin::repositories::config::acl_detect::GatewayAclDecision;

use template_test_common::TempDb;
use template_test_common::seed::{RequestSpec, at, insert_request, insert_user_by_id, unique};

fn decision_json() -> serde_json::Value {
    serde_json::json!([{ "rule": "gateway_route", "access": "deny" }])
}

#[tokio::test]
async fn list_recent_unrejected_requests_includes_a_fresh_completed_request() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let user = unique("u");
    let user_id = insert_user_by_id(&db.pool, &user).await;
    let id = unique("req");
    insert_request(
        &db.pool,
        &RequestSpec {
            model: "claude-sonnet-4-5-20250929",
            ..RequestSpec::completed(&id, &user_id)
        },
    )
    .await;

    let rows = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool)
        .config
        .list_recent_unrejected_requests(60)
        .await
        .expect("list recent requests");

    let found = rows.iter().find(|r| r.id == id).expect("seeded request");
    assert_eq!(found.user_id.as_str(), user);
    assert_eq!(found.model, "claude-sonnet-4-5-20250929");
    assert!(
        found.session_id.is_none(),
        "a request with no session must not synthesize one"
    );

    db.cleanup().await;
}

#[tokio::test]
async fn list_recent_unrejected_requests_omits_rejected_requests() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let user = insert_user_by_id(&db.pool, &unique("u")).await;

    let rejected = unique("req-rej");
    insert_request(
        &db.pool,
        &RequestSpec {
            status: "rejected",
            ..RequestSpec::completed(&rejected, &user)
        },
    )
    .await;

    let completed = unique("req-ok");
    insert_request(&db.pool, &RequestSpec::completed(&completed, &user)).await;

    let rows = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool)
        .config
        .list_recent_unrejected_requests(60)
        .await
        .expect("list recent requests");

    assert!(!rows.iter().any(|r| r.id == rejected));
    assert!(rows.iter().any(|r| r.id == completed));

    db.cleanup().await;
}

#[tokio::test]
async fn list_recent_unrejected_requests_omits_rows_outside_the_window() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let user = insert_user_by_id(&db.pool, &unique("u")).await;
    let id = unique("req-old");
    insert_request(
        &db.pool,
        &RequestSpec {
            created_at: at(2001, 3, 2, 9),
            ..RequestSpec::completed(&id, &user)
        },
    )
    .await;

    let rows = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool)
        .config
        .list_recent_unrejected_requests(5)
        .await
        .expect("list recent requests");

    assert!(
        !rows.iter().any(|r| r.id == id),
        "a request older than the window must not be re-evaluated"
    );

    db.cleanup().await;
}

#[tokio::test]
async fn insert_gateway_acl_decision_writes_one_auditable_row() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let user = unique("u");
    insert_user_by_id(&db.pool, &user).await;
    let decision_id = unique("dec");
    let rules = decision_json();

    systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool)
        .config
        .insert_gateway_acl_decision(GatewayAclDecision {
            decision_id: &decision_id,
            user_id: &user,
            session_id: "sess-1",
            model: "claude-opus-4-5-20251101",
            agent_scope: "gateway",
            decision: "deny",
            reason: "route not granted",
            evaluated_rules: &rules,
        })
        .await
        .expect("insert gateway acl decision");

    let row = sqlx::query_as::<_, (String, String, String)>(
        "SELECT policy, decision, tool_name FROM governance_decisions WHERE id = $1",
    )
    .bind(&decision_id)
    .fetch_one(&*db.pool)
    .await
    .expect("read back decision");

    assert_eq!(
        row.0, "gateway_acl",
        "the detector's rows must be attributable to the redundancy check"
    );
    assert_eq!(row.1, "deny");
    assert_eq!(
        row.2, "claude-opus-4-5-20251101",
        "the model stands in for the tool name on the gateway path"
    );

    db.cleanup().await;
}

#[tokio::test]
async fn insert_gateway_acl_decision_rejects_a_duplicate_id() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let repos = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool);
    let user = unique("u");
    insert_user_by_id(&db.pool, &user).await;
    let decision_id = unique("dec");
    let rules = decision_json();
    let decision = || GatewayAclDecision {
        decision_id: &decision_id,
        user_id: &user,
        session_id: "sess-1",
        model: "m",
        agent_scope: "gateway",
        decision: "deny",
        reason: "r",
        evaluated_rules: &rules,
    };

    repos
        .config
        .insert_gateway_acl_decision(decision())
        .await
        .expect("first insert");
    let second = repos.config.insert_gateway_acl_decision(decision()).await;

    assert!(
        second.is_err(),
        "the decision id is the primary key, so a replay must not silently pass"
    );

    db.cleanup().await;
}
