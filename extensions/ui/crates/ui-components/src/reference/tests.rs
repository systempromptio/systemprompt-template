//! The reference scan: which marks count, which are skipped, and how a row
//! reads back as a reference.

use super::{KnownReferences, Reference, distinct, references, references_known, set_known};

fn groups() -> Vec<String> {
    vec![
        "sales".to_owned(),
        "sales-eu".to_owned(),
        "café".to_owned(),
        "123".to_owned(),
    ]
}

fn people() -> Vec<String> {
    vec!["ada".to_owned(), "scout".to_owned(), "zoë".to_owned()]
}

fn found(text: &str) -> Vec<Reference> {
    references(text, &groups(), &people())
        .into_iter()
        .map(|(_, r)| r)
        .collect()
}

fn group(name: &str) -> Reference {
    Reference::Group(name.to_owned())
}

fn person(name: &str) -> Reference {
    Reference::Person(name.to_owned())
}

#[test]
fn a_known_group_and_person_are_found_with_their_ranges() {
    let text = "ask @ada in #sales";
    let hits = references(text, &groups(), &people());
    assert_eq!(hits.len(), 2);
    assert_eq!(&text[hits[0].0.clone()], "@ada");
    assert_eq!(hits[0].1, person("ada"));
    assert_eq!(&text[hits[1].0.clone()], "#sales");
    assert_eq!(hits[1].1, group("sales"));
}

#[test]
fn an_unknown_name_is_not_a_reference() {
    assert_eq!(found("see #general and @bob").len(), 0);
    assert_eq!(found("issue #42 is open").len(), 0);
}

#[test]
fn a_number_is_a_reference_only_when_a_group_has_that_name() {
    assert_eq!(found("room #123 now"), vec![group("123")]);
    assert_eq!(found("room #1234 now").len(), 0);
}

#[test]
fn case_does_not_matter_and_the_known_spelling_is_kept() {
    assert_eq!(
        found("#SALES and @Ada"),
        vec![group("sales"), person("ada")]
    );
}

#[test]
fn the_longest_known_name_wins() {
    assert_eq!(found("post in #sales-eu today"), vec![group("sales-eu")]);
}

#[test]
fn punctuation_after_a_token_ends_it() {
    assert_eq!(
        found("Thanks @ada, see #sales. Or (#sales-eu)! @scout?"),
        vec![
            person("ada"),
            group("sales"),
            group("sales-eu"),
            person("scout")
        ]
    );
}

#[test]
fn a_longer_word_is_not_a_reference() {
    assert_eq!(found("#salesforce and @adam").len(), 0);
}

#[test]
fn an_email_address_is_not_a_mention() {
    assert_eq!(found("write to ada@scout.io or x@ada").len(), 0);
}

#[test]
fn a_url_hides_its_fragment_and_its_at() {
    assert_eq!(
        found("https://example.com/#sales and https://x.io/@ada").len(),
        0
    );
    assert_eq!(found("www.example.com/page#sales").len(), 0);
}

#[test]
fn code_spans_hide_references() {
    assert_eq!(found("run `grep #sales` now").len(), 0);
    assert_eq!(found("```\n@ada #sales\n```").len(), 0);
    assert_eq!(found("`code` then #sales"), vec![group("sales")]);
}

#[test]
fn an_unclosed_backtick_hides_nothing() {
    assert_eq!(found("a ` then #sales"), vec![group("sales")]);
}

#[test]
fn multi_byte_text_keeps_char_boundaries() {
    let text = "Grüße an @zoë im #café, merci";
    let hits = references(text, &groups(), &people());
    assert_eq!(&text[hits[0].0.clone()], "@zoë");
    assert_eq!(&text[hits[1].0.clone()], "#café");
    assert_eq!(found("@ZOË"), vec![person("zoë")]);
}

#[test]
fn a_sigil_in_the_known_list_is_ignored() {
    let hits = references("in #ops", &["#ops".to_owned()], &[]);
    assert_eq!(hits[0].1, group("ops"));
}

#[test]
fn duplicates_collapse_in_order() {
    let hits = references("#sales @ada #SALES @ada #sales-eu", &groups(), &people());
    assert_eq!(hits.len(), 5);
    assert_eq!(
        distinct(&hits),
        vec![group("sales"), person("ada"), group("sales-eu")]
    );
}

#[test]
fn the_known_lists_set_by_the_host_are_read() {
    set_known(KnownReferences {
        groups: vec!["ops".to_owned()],
        people: Vec::new(),
    });
    assert_eq!(references_known("#ops").len(), 1);
    set_known(KnownReferences::default());
    assert_eq!(references_known("#ops").len(), 0);
}

#[test]
fn a_reference_reads_back_from_a_row() {
    assert_eq!(Reference::from_row("@ada"), person("ada"));
    assert_eq!(Reference::from_row("#sales"), group("sales"));
    assert_eq!(Reference::from_row("sales"), group("sales"));
    assert_eq!(group("sales").label(), "#sales");
    assert_eq!(person("ada").label(), "@ada");
}
