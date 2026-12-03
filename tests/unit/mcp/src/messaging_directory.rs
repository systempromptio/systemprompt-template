//! The members directory's rules: each account's kind, who may be messaged,
//! the default all-see-all visibility and the page cursor.

use chrono::Utc;
use systemprompt::identifiers::UserId;
use systemprompt::users::{AccountKind, User, UserStatus};
use systemprompt_messaging::rules::{MemberKind, can_see, member_kind, messageable, parse_cursor};

fn user(id: &str) -> User {
    User {
        id: UserId::new(id),
        name: id.to_owned(),
        email: format!("{id}@example.invalid"),
        full_name: None,
        display_name: None,
        status: UserStatus::Active,
        email_verified: true,
        roles: vec!["user".to_owned()],
        avatar_url: None,
        is_bot: false,
        is_scanner: false,
        created_at: Utc::now(),
        updated_at: Utc::now(),
        account_kind: AccountKind::Person,
    }
}

#[test]
fn people_anonymous_and_service_accounts_are_told_apart() {
    assert_eq!(member_kind(&user("alice")), MemberKind::Person);
    let anonymous = User {
        roles: vec!["anonymous".to_owned()],
        ..user("visitor")
    };
    assert_eq!(member_kind(&anonymous), MemberKind::Anonymous);
    let service = User {
        account_kind: AccountKind::Service,
        ..user("svc")
    };
    assert_eq!(member_kind(&service), MemberKind::Service);
    assert_eq!(
        member_kind(&User {
            is_bot: true,
            ..user("bot")
        }),
        MemberKind::Service
    );
    assert_eq!(
        member_kind(&User {
            is_scanner: true,
            ..user("scan")
        }),
        MemberKind::Service
    );
}

#[test]
fn only_active_people_and_anonymous_users_can_be_messaged() {
    assert!(messageable(&user("alice")));
    assert!(messageable(&User {
        roles: vec!["anonymous".to_owned()],
        ..user("visitor")
    }));
    assert!(!messageable(&User {
        account_kind: AccountKind::Service,
        ..user("svc")
    }));
    assert!(!messageable(&User {
        is_bot: true,
        ..user("bot")
    }));
    assert!(!messageable(&User {
        status: UserStatus::Suspended,
        ..user("gone")
    }));
}

#[test]
fn every_member_sees_every_messageable_member_by_default() {
    let viewer = user("alice");
    assert!(can_see(&viewer, &user("bob")));
    assert!(can_see(&viewer, &viewer));
    assert!(!can_see(
        &viewer,
        &User {
            account_kind: AccountKind::Service,
            ..user("svc")
        }
    ));
}

#[test]
fn the_cursor_is_an_offset_and_anything_else_is_refused() {
    assert_eq!(parse_cursor(None).unwrap(), 0);
    assert_eq!(parse_cursor(Some("")).unwrap(), 0);
    assert_eq!(parse_cursor(Some("150")).unwrap(), 150);
    assert!(parse_cursor(Some("-1")).is_err());
    assert!(parse_cursor(Some("abc")).is_err());
}
