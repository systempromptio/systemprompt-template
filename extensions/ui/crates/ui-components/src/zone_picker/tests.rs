//! The unlisted-zone case of `DynWork`'s schedule.test.ts and fields'
//! selectChoices.

use super::{matching, selected, zone_options};

#[test]
fn a_listed_zone_adds_nothing() {
    let options = zone_options("Europe/Brussels", &["UTC", "Europe/Brussels"]);
    assert_eq!(options.len(), 2);
    assert_eq!(selected("Europe/Brussels", &options), Some(1));
}

#[test]
fn an_unlisted_stored_zone_stays_selectable() {
    let options = zone_options("Asia/Kathmandu", &["UTC"]);
    assert_eq!(options, vec!["UTC".to_owned(), "Asia/Kathmandu".to_owned()]);
    assert_eq!(selected("Asia/Kathmandu", &options), Some(1));
}

#[test]
fn an_empty_stored_zone_selects_nothing() {
    let options = zone_options("", &["UTC"]);
    assert_eq!(selected("", &options), None);
}

#[test]
fn a_search_matches_each_word_ignoring_case_and_underscores() {
    let options = zone_options(
        "",
        &["America/New_York", "Europe/Brussels", "Asia/Ho_Chi_Minh"],
    );
    assert_eq!(matching(&options, "new york"), [0]);
    assert_eq!(matching(&options, "NEW_YORK"), [0]);
    assert_eq!(matching(&options, "chi asia"), [2]);
    assert_eq!(matching(&options, "e"), [0, 1]);
    assert_eq!(matching(&options, ""), [0, 1, 2]);
    assert_eq!(matching(&options, "z\u{fc}rich"), Vec::<usize>::new());
}
