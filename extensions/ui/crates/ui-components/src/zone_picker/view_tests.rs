//! The zone picker drawn: `DynWork`'s schedule zones (a searchable list the
//! caller passes in, a stored zone the list lacks kept and chosen), the
//! keys that move and choose, and its empty and disabled states.

use super::{ZonePicker, ZoneState, matching};
use crate::locale::Locale;
use crate::row_editor::harness::{click, field, find, has, key, node, runtime, tokens};
use crate::theme::rune::{Cx, El, Key};

const ZONES: [&str; 4] = [
    "America/New_York",
    "Europe/Amsterdam",
    "Europe/London",
    "UTC",
];

struct State {
    picker: ZoneState,
    stored: String,
    disabled: bool,
}

impl State {
    fn new(stored: &str) -> Self {
        Self {
            picker: ZoneState::default(),
            stored: stored.to_owned(),
            disabled: false,
        }
    }
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    ZonePicker::new(
        "tz",
        "Time zone",
        |s: &mut State| &mut s.picker,
        |s: &mut State, zone| s.stored = zone.to_owned(),
    )
    .zones(&ZONES, &s.stored)
    .locale(Locale::En)
    .size_class(crate::size_class::SizeClass::Regular)
    .disabled(s.disabled)
    .build(tokens(), &s.picker)
}

#[test]
fn a_search_keeps_the_zones_holding_every_word() {
    let options: Vec<String> = ZONES.iter().map(|z| (*z).to_owned()).collect();
    assert_eq!(matching(&options, "europe lon"), [2]);
    assert_eq!(matching(&options, "new york"), [0]);
    assert_eq!(matching(&options, "").len(), 4);
}

#[test]
fn the_stored_zone_is_chosen_and_an_unlisted_one_is_kept() {
    let rt = runtime(State::new("Mars/Olympus"), view);
    let tree = rt.accessibility_json();
    let kept = node(&tree, "tz-zone-4");
    assert!(has(kept, "selected"), "{tree:#}");
    assert_eq!(
        field(kept, "description"),
        Some("Saved with this schedule, not in the list")
    );
    let rt = runtime(State::new("UTC"), view);
    assert!(has(node(&rt.accessibility_json(), "tz-zone-3"), "selected"));
}

#[test]
fn typing_narrows_and_the_keys_choose() {
    let mut rt = runtime(State::new("UTC"), view);
    click(&mut rt, "tz-search-input");
    key(&mut rt, Key::Text("europe".into()));
    let tree = rt.accessibility_json();
    assert!(find(&tree, "tz-zone-0").is_none());
    key(&mut rt, Key::Down);
    key(&mut rt, Key::Enter);
    assert_eq!(rt.state.stored, "Europe/London");
}

#[test]
fn a_press_chooses_and_nothing_matching_says_so() {
    let mut rt = runtime(State::new("UTC"), view);
    click(&mut rt, "tz-zone-1");
    assert_eq!(rt.state.stored, "Europe/Amsterdam");
    click(&mut rt, "tz-search-input");
    key(&mut rt, Key::Text("zzz".into()));
    let tree = rt.accessibility_json();
    assert!(find(&tree, "tz-none").is_some(), "{tree:#}");
}

#[test]
fn a_disabled_picker_chooses_nothing() {
    let mut state = State::new("UTC");
    state.disabled = true;
    let mut rt = runtime(state, view);
    assert!(has(node(&rt.accessibility_json(), "tz-zone-1"), "disabled"));
    click(&mut rt, "tz-zone-1");
    assert_eq!(rt.state.stored, "UTC");
}
