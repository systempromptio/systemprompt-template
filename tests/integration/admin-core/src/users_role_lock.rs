//! The last-platform-admin guard: only active admins count, and role
//! changes serialise on one lock.

use std::time::Duration;

use systemprompt::users::{UserRepository, UserStatus};
use systemprompt_web_admin::repositories::AdminRepositories;
use template_test_common::TempDb;
use template_test_common::seed::{insert_user_full, unclaimed_email, unique};

#[tokio::test]
async fn a_suspended_platform_admin_is_not_counted() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let repos = AdminRepositories::new(&db.pool);
    let before = repos
        .users
        .count_active_platform_admins()
        .await
        .expect("count");
    let admin = ["platform_admin".to_owned()];

    let suspended = insert_user_full(
        &db.pool,
        &unique("susp"),
        &unclaimed_email("susp"),
        None,
        &admin,
    )
    .await;
    UserRepository::new(&db.db_pool())
        .update_status(&suspended, UserStatus::Suspended)
        .await
        .expect("suspend");
    assert_eq!(
        repos
            .users
            .count_active_platform_admins()
            .await
            .expect("count"),
        before
    );

    insert_user_full(
        &db.pool,
        &unique("act"),
        &unclaimed_email("act"),
        None,
        &admin,
    )
    .await;
    assert_eq!(
        repos
            .users
            .count_active_platform_admins()
            .await
            .expect("count"),
        before + 1
    );
    db.cleanup().await;
}

#[tokio::test]
async fn a_second_role_change_waits_for_the_first() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let repos = AdminRepositories::new(&db.pool);
    let first = repos.users.lock_role_changes().await.expect("first lock");

    let blocked =
        tokio::time::timeout(Duration::from_millis(300), repos.users.lock_role_changes()).await;
    assert!(
        blocked.is_err(),
        "a second change must wait while the first holds the lock"
    );

    first.release().await.expect("release");
    let second = tokio::time::timeout(Duration::from_secs(5), repos.users.lock_role_changes())
        .await
        .expect("the lock frees on release")
        .expect("second lock");
    second.release().await.expect("release");
    db.cleanup().await;
}
