//! The cases of `DynWork`'s mention.test.ts for typing, insert, segments and
//! erase.

use super::{Segment, erase, insert, segments, typing};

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
fn insert_writes_the_label_and_a_space() {
    let edited = insert("hi @an there", 3, 6, "Ann Lee");
    assert_eq!(edited.text, "hi @Ann Lee  there");
    assert_eq!(edited.caret, 12);
}

#[test]
fn segments_split_mentions_out_longest_name_first() {
    let parts = segments("ask @Ann Lee now", &["Ann", "Ann Lee"]);
    assert_eq!(
        parts,
        vec![
            Segment {
                text: "ask ".into(),
                mention: false
            },
            Segment {
                text: "@Ann Lee".into(),
                mention: true
            },
            Segment {
                text: " now".into(),
                mention: false
            },
        ]
    );
}

#[test]
fn a_name_followed_by_a_letter_is_not_a_mention() {
    assert_eq!(segments("@Annie", &["Ann"]).len(), 1);
    assert!(!segments("@Annie", &["Ann"])[0].mention);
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
