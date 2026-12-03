//! The cases of `DynWork`'s mention.test.ts for typing, mentions and erase.

use super::{erase, mentions, typing};

#[test]
fn an_at_at_the_start_opens_the_picker() {
    let found = typing("@an", 3).map(|t| (t.start, t.query));
    assert_eq!(found, Some((0, "an".into())));
}

#[test]
fn an_at_after_a_space_opens_the_picker() {
    let found = typing("hi @", 4).map(|t| (t.start, t.query));
    assert_eq!(found, Some((3, String::new())));
}

#[test]
fn an_at_inside_a_word_does_not() {
    assert_eq!(typing("me@home", 7), None);
}

#[test]
fn a_space_after_the_word_ends_the_mention() {
    assert_eq!(typing("@ann is", 7), None);
}

#[test]
fn mentions_are_found_longest_name_first() {
    assert_eq!(mentions("ask @Ann Lee now", &["Ann", "Ann Lee"]), [(4, 12)]);
}

#[test]
fn a_name_followed_by_a_letter_is_not_a_mention() {
    assert_eq!(mentions("@Annie", &["Ann"]), Vec::<(usize, usize)>::new());
}

#[test]
fn backspace_right_after_a_mention_takes_it_whole() {
    let edited = erase("hi @Ann", 7, &["Ann"]).map(|e| (e.text, e.caret));
    assert_eq!(edited, Some(("hi ".into(), 3)));
}

#[test]
fn backspace_inside_a_mention_takes_it_whole() {
    assert!(erase("@Ann x", 2, &["Ann"]).is_some());
}

#[test]
fn backspace_before_a_mention_deletes_as_usual() {
    assert_eq!(erase("x @Ann", 2, &["Ann"]), None);
    assert_eq!(erase("x @Ann", 1, &[]), None);
}
