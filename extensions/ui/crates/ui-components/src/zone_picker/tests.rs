//! The unlisted-zone case of `DynWork`'s schedule.test.ts and fields'
//! selectChoices.

use super::{selected, zone_options};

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
