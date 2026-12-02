//! Matches, merges and the empty query.

use super::{Run, runs};

#[test]
fn matches_ignore_case() {
    assert_eq!(
        runs("Brain notes", "brain"),
        vec![
            Run {
                text: "Brain".into(),
                hit: true
            },
            Run {
                text: " notes".into(),
                hit: false
            },
        ]
    );
}

#[test]
fn overlapping_words_merge() {
    let hits: Vec<_> = runs("abcd", "abc bcd")
        .into_iter()
        .filter(|r| r.hit)
        .collect();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].text, "abcd");
}

#[test]
fn an_empty_query_is_one_plain_run() {
    assert_eq!(
        runs("x", " "),
        vec![Run {
            text: "x".into(),
            hit: false
        }]
    );
}
