//! A discovery that states nothing is asked again after a growing wait, up
//! to the limit, and a landed sync asks again at once; a stated offer stops
//! the retries.

use systemprompt_harness::client::screen::destinations::{DestinationAdmission, DestinationsModel};

use super::super::destinations::PROBE_LIMIT;
use super::super::listing::probe_wait;
use super::super::{Effect, Event};
use super::signed_in;

fn again(effects: &[Effect]) -> Option<u32> {
    effects.iter().find_map(|e| match e {
        Effect::DiscoverAgain(_, attempt) => Some(*attempt),
        _ => None,
    })
}

#[test]
fn an_unstated_discovery_is_asked_again_until_the_limit() {
    let mut app = signed_in();
    for attempt in 1..=PROBE_LIMIT {
        app.on(Event::Discovered(DestinationsModel::unstated()));
        assert_eq!(again(&app.take_effects()), Some(attempt));
    }
    app.on(Event::Discovered(DestinationsModel::unstated()));
    assert_eq!(again(&app.take_effects()), None, "no retry past the limit");
}

#[test]
fn a_stated_offer_stops_the_retries() {
    let mut app = signed_in();
    app.on(Event::Discovered(DestinationsModel::unstated()));
    app.take_effects();
    let stated = DestinationsModel::from_fn(|_| DestinationAdmission::Admitted);
    app.on(Event::Discovered(stated));
    assert_eq!(again(&app.take_effects()), None);
    assert_eq!(app.admissions.probes, 0);
}

#[test]
fn the_wait_grows_and_is_bounded() {
    assert!(probe_wait(2) > probe_wait(1));
    assert!(probe_wait(u32::MAX) <= std::time::Duration::from_secs(60));
}
