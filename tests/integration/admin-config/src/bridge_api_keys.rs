//! `repositories::bridge::api_keys` — personal access token issue, listing,
//! and revocation.

use chrono::{Duration, Utc};
use systemprompt_web_admin::repositories::bridge::BridgeRepoError;
use systemprompt_web_admin::repositories::bridge::api_keys::API_KEY_PREFIX;

use systemprompt::identifiers::UserId;
use template_test_common::TempDb;
use template_test_common::seed::{insert_user_by_id, unique};

#[tokio::test]
async fn issue_api_key_returns_a_secret_that_extends_its_prefix() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let user = unique("u");
    insert_user_by_id(&db.pool, &user).await;

    let issued = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool)
        .bridge
        .issue_api_key(&UserId::new(&user), "laptop", None)
        .await
        .expect("issue key");

    assert!(issued.key_prefix.starts_with(API_KEY_PREFIX));
    assert!(issued.secret.starts_with(&issued.key_prefix));
    assert!(issued.created_at.is_some());
    assert!(issued.expires_at.is_none());

    db.cleanup().await;
}

#[tokio::test]
async fn issue_api_key_stores_only_a_hash_of_the_secret() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let user = unique("u");
    insert_user_by_id(&db.pool, &user).await;

    let issued = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool)
        .bridge
        .issue_api_key(&UserId::new(&user), "laptop", None)
        .await
        .expect("issue key");

    let hash = sqlx::query_scalar::<_, String>("SELECT key_hash FROM user_api_keys WHERE id = $1")
        .bind(&issued.id)
        .fetch_one(&*db.pool)
        .await
        .expect("read stored hash");
    assert_ne!(hash, issued.secret);
    assert!(!hash.contains(&issued.secret));

    db.cleanup().await;
}

#[tokio::test]
async fn issue_api_key_trims_the_name_and_rejects_a_blank_one() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let repos = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool);
    let user = unique("u");
    insert_user_by_id(&db.pool, &user).await;

    let issued = repos
        .bridge
        .issue_api_key(&UserId::new(&user), "  laptop  ", None)
        .await
        .expect("issue key");
    let blank = repos
        .bridge
        .issue_api_key(&UserId::new(&user), "   ", None)
        .await;

    assert_eq!(issued.name, "laptop");
    assert!(matches!(blank, Err(BridgeRepoError::Validation(_))));

    db.cleanup().await;
}

#[tokio::test]
async fn issue_api_key_records_an_expiry_when_one_is_given() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let user = unique("u");
    insert_user_by_id(&db.pool, &user).await;
    let expires = Utc::now() + Duration::days(30);

    let issued = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool)
        .bridge
        .issue_api_key(&UserId::new(&user), "laptop", Some(expires))
        .await
        .expect("issue key");

    assert!(issued.expires_at.is_some());

    db.cleanup().await;
}

#[tokio::test]
async fn issue_api_key_fails_for_a_user_who_does_not_exist() {
    let Some(db) = TempDb::create().await else {
        return;
    };

    let result = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool)
        .bridge
        .issue_api_key(&UserId::new(unique("ghost")), "laptop", None)
        .await;

    assert!(matches!(result, Err(BridgeRepoError::Database(_))));

    db.cleanup().await;
}

#[tokio::test]
async fn issued_keys_are_distinct_across_calls() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let repos = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool);
    let user = unique("u");
    insert_user_by_id(&db.pool, &user).await;

    let first = repos
        .bridge
        .issue_api_key(&UserId::new(&user), "one", None)
        .await
        .expect("issue first key");
    let second = repos
        .bridge
        .issue_api_key(&UserId::new(&user), "two", None)
        .await
        .expect("issue second key");

    assert_ne!(first.id, second.id);
    assert_ne!(first.key_prefix, second.key_prefix);
    assert_ne!(first.secret, second.secret);

    db.cleanup().await;
}

#[tokio::test]
async fn api_keys_are_empty_before_any_are_issued() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let user = unique("u");
    insert_user_by_id(&db.pool, &user).await;

    let rows = db.api_keys_of(&user).await;

    assert!(rows.is_empty());

    db.cleanup().await;
}

#[tokio::test]
async fn api_keys_are_scoped_to_that_user() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let repos = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool);
    let mine = unique("u");
    let theirs = unique("u");
    insert_user_by_id(&db.pool, &mine).await;
    insert_user_by_id(&db.pool, &theirs).await;
    repos
        .bridge
        .issue_api_key(&UserId::new(&theirs), "theirs", None)
        .await
        .expect("issue their key");
    let own = repos
        .bridge
        .issue_api_key(&UserId::new(&mine), "mine", None)
        .await
        .expect("issue my key");

    let rows = db.api_keys_of(&mine).await;

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id.as_str(), own.id);
    assert!(rows[0].revoked_at.is_none());
    assert!(rows[0].last_used_at.is_none());

    db.cleanup().await;
}

#[tokio::test]
async fn revoke_api_key_reports_whether_it_changed_anything() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let repos = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool);
    let user = unique("u");
    insert_user_by_id(&db.pool, &user).await;
    let issued = repos
        .bridge
        .issue_api_key(&UserId::new(&user), "laptop", None)
        .await
        .expect("issue key");

    let first = repos
        .bridge
        .revoke_api_key(&UserId::new(&user), &issued.id)
        .await
        .expect("revoke");
    let second = repos
        .bridge
        .revoke_api_key(&UserId::new(&user), &issued.id)
        .await
        .expect("revoke again");

    assert!(first);
    assert!(!second, "an already-revoked key is not revoked twice");
    let rows = db.api_keys_of(&user).await;
    assert!(rows[0].revoked_at.is_some());

    db.cleanup().await;
}

#[tokio::test]
async fn revoke_api_key_will_not_revoke_someone_elses_key() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let repos = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool);
    let owner = unique("u");
    let stranger = unique("u");
    insert_user_by_id(&db.pool, &owner).await;
    insert_user_by_id(&db.pool, &stranger).await;
    let issued = repos
        .bridge
        .issue_api_key(&UserId::new(&owner), "laptop", None)
        .await
        .expect("issue key");

    let revoked = repos
        .bridge
        .revoke_api_key(&UserId::new(&stranger), &issued.id)
        .await
        .expect("attempt revoke");

    assert!(!revoked, "the key id alone must not authorise a revoke");

    db.cleanup().await;
}
