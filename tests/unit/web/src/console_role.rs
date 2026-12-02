//! The `project_manager` semi-admin role: which role sets reach the admin
//! dashboard and the derived history view that widens for it.
//!
//! The route gates themselves are pinned by the contract suite; this covers
//! the pure rules underneath them.

use systemprompt::models::auth::UserType;
use systemprompt_web_admin::repositories::analytics::conversations::roles_grant_full_history;
use systemprompt_web_admin::types::{
    NotSignedIn, ROLE_ADMIN, ROLE_PROJECT_MANAGER, ROLE_USER, roles_grant_console,
    roles_grant_manage, roles_grant_platform,
};

fn roles(list: &[&str]) -> Vec<String> {
    list.iter().map(|r| (*r).to_owned()).collect()
}

#[test]
fn only_the_admin_roles_and_project_manager_reach_the_console() {
    assert!(roles_grant_console(&roles(&[ROLE_ADMIN])));
    assert!(roles_grant_console(&roles(&["platform_admin"])));
    assert!(roles_grant_console(&roles(&[
        ROLE_PROJECT_MANAGER,
        ROLE_USER
    ])));
    assert!(!roles_grant_console(&roles(&[ROLE_USER])));
    assert!(!roles_grant_console(&roles(&["developer"])));
    assert!(!roles_grant_console(&roles(&["auditor"])));
    assert!(!roles_grant_console(&[]));
}

#[test]
fn a_project_manager_is_not_an_admin() {
    let pm = roles(&[ROLE_PROJECT_MANAGER, ROLE_USER]);
    assert!(roles_grant_console(&pm));
    assert!(
        !roles_grant_manage(&pm),
        "is_admin still guards every privileged mutation and must mean the write tier alone"
    );
    assert!(!roles_grant_platform(&pm));
}



#[test]
fn a_project_manager_sees_every_conversation() {
    assert!(roles_grant_full_history(&roles(&[
        ROLE_PROJECT_MANAGER,
        ROLE_USER
    ])));
    assert!(!roles_grant_full_history(&roles(&[ROLE_USER])));
}

#[test]
fn an_anonymous_session_token_is_never_a_console_principal() {
    assert_eq!(
        NotSignedIn::refuse_token(UserType::Anon),
        Err(NotSignedIn::AnonymousSession)
    );
    assert_eq!(NotSignedIn::refuse_token(UserType::User), Ok(()));
    assert_eq!(NotSignedIn::refuse_token(UserType::Admin), Ok(()));
}
