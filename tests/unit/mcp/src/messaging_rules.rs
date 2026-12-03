//! The messaging member's pure rules: the DM pair key, body and channel-name
//! validation, `@username` mentions and the notification excerpt.

use systemprompt::identifiers::UserId;
use systemprompt_messaging::rules::{
    MAX_BODY_CHARS, checked_body, checked_channel_name, dm_key, excerpt_of, mentioned_names,
};

#[test]
fn dm_key_is_the_same_from_either_side() {
    let alice = UserId::new("user-a");
    let bob = UserId::new("user-b");
    assert_eq!(dm_key(&alice, &bob), dm_key(&bob, &alice));
    assert_eq!(dm_key(&alice, &bob), "user-a|user-b");
}

#[test]
fn dm_key_differs_for_different_pairs() {
    let alice = UserId::new("user-a");
    let bob = UserId::new("user-b");
    let carol = UserId::new("user-c");
    assert_ne!(dm_key(&alice, &bob), dm_key(&alice, &carol));
    assert_ne!(dm_key(&alice, &bob), dm_key(&bob, &carol));
}

#[test]
fn body_is_trimmed() {
    assert_eq!(checked_body("  hello \n").unwrap(), "hello");
}

#[test]
fn empty_or_blank_body_is_refused() {
    assert!(checked_body("").is_err());
    assert!(checked_body(" \n\t ").is_err());
}

#[test]
fn body_limit_counts_characters_not_bytes() {
    let at_limit = "é".repeat(MAX_BODY_CHARS);
    assert_eq!(checked_body(&at_limit).unwrap().chars().count(), MAX_BODY_CHARS);
    let over = "é".repeat(MAX_BODY_CHARS + 1);
    assert!(checked_body(&over).is_err());
}

#[test]
fn channel_name_is_normalised() {
    assert_eq!(checked_channel_name(" #Team ").unwrap(), "team");
    assert_eq!(checked_channel_name("dev-ops_2").unwrap(), "dev-ops_2");
}

#[test]
fn channel_name_outside_the_alphabet_or_length_is_refused() {
    assert!(checked_channel_name("").is_err());
    assert!(checked_channel_name("#").is_err());
    assert!(checked_channel_name("two words").is_err());
    assert!(checked_channel_name("caf\u{e9}").is_err());
    assert!(checked_channel_name(&"a".repeat(41)).is_err());
    assert!(checked_channel_name(&"a".repeat(40)).is_ok());
}

#[test]
fn mentions_are_lowercased_deduplicated_and_sorted() {
    let names = mentioned_names("@Bob, can you and @alice look? Thanks @bob. (@carol)");
    assert_eq!(names, vec!["alice", "bob", "carol"]);
}

#[test]
fn an_email_address_is_not_a_mention() {
    assert!(mentioned_names("write to alice@example.com").is_empty());
    assert!(mentioned_names("a lone @ sign").is_empty());
}

#[test]
fn excerpt_keeps_short_bodies_and_cuts_long_ones() {
    let short = "x".repeat(200);
    assert_eq!(excerpt_of(&short), short);
    let long = "y".repeat(201);
    let cut = excerpt_of(&long);
    assert_eq!(cut, format!("{}...", "y".repeat(200)));
}
