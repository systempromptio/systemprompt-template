//! The date-time input drawn: keys that step and type a segment, the value
//! said in the locale, and the problems announced.

use super::{DateTimeInput, DateTimeState, parse};
use crate::locale::Locale;
use crate::row_editor::harness::{click, field, find, has, key, node, runtime, tokens};
use crate::theme::rune::{Cx, El, Key};
use crate::zone_picker::ZoneState;

const ZONES: [&str; 2] = ["Europe/Brussels", "UTC"];

struct State {
    input: DateTimeState,
    locale: Locale,
}

fn state(wall: &str, zone: &str) -> State {
    State {
        input: DateTimeState::new(parse(wall).expect("wall"), zone),
        locale: Locale::En,
    }
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    DateTimeInput::new(
        "when",
        "Runs at",
        |s: &mut State| &mut s.input,
        |s: &mut State| -> &mut ZoneState { &mut s.input.picker },
        |s: &mut State, zone| s.input.zone = zone.to_owned(),
    )
    .zones(&ZONES)
    .locale(s.locale)
    .build(tokens(), &s.input)
}

#[test]
fn up_and_down_step_the_focused_segment() {
    let mut rt = runtime(state("2026-01-31 10:00", "UTC"), view);
    click(&mut rt, "when-month");
    key(&mut rt, Key::Up);
    assert_eq!(rt.state.input.wall, parse("2026-02-28 10:00").unwrap());
    click(&mut rt, "when-hour");
    key(&mut rt, Key::Down);
    assert_eq!(rt.state.input.wall, parse("2026-02-28 09:00").unwrap());
}

#[test]
fn digits_typed_fill_a_segment() {
    let mut rt = runtime(state("2026-01-31 10:00", "UTC"), view);
    click(&mut rt, "when-minute");
    key(&mut rt, Key::Text("4".into()));
    assert_eq!(
        field(node(&rt.accessibility_json(), "when-minute"), "value"),
        Some("4")
    );
    key(&mut rt, Key::Text("5".into()));
    assert_eq!(rt.state.input.wall, parse("2026-01-31 10:45").unwrap());
}

#[test]
fn a_half_typed_segment_is_taken_when_focus_moves_on() {
    let mut rt = runtime(state("2026-01-31 10:00", "UTC"), view);
    click(&mut rt, "when-hour");
    key(&mut rt, Key::Text("7".into()));
    key(&mut rt, Key::Tab);
    assert_eq!(rt.state.input.wall, parse("2026-01-31 07:00").unwrap());
    assert_eq!(rt.state.input.typed, None);
    click(&mut rt, "when-minute");
    key(&mut rt, Key::Text("3".into()));
    click(&mut rt, "when-hour");
    key(&mut rt, Key::Up);
    assert_eq!(rt.state.input.wall, parse("2026-01-31 08:03").unwrap());
}

#[test]
fn the_value_is_said_in_the_locale() {
    let said = super::view::said(Locale::Es, parse("2026-12-02 09:05").unwrap(), "UTC");
    assert!(
        said.contains("diciembre") && said.contains("09:05"),
        "{said}"
    );
}

#[test]
fn a_skipped_hour_is_announced_and_marks_the_group_invalid() {
    let rt = runtime(state("2026-03-29 02:30", "Europe/Brussels"), view);
    let tree = rt.accessibility_json();
    assert!(find(&tree, "when-problem").is_some(), "{tree:#}");
    assert!(has(node(&tree, "when"), "invalid"));
    let rt = runtime(state("2026-03-29 03:30", "Europe/Brussels"), view);
    assert!(find(&rt.accessibility_json(), "when-problem").is_none());
}

#[test]
fn choosing_a_zone_moves_the_value_there() {
    let mut rt = runtime(state("2026-06-01 08:00", "UTC"), view);
    click(&mut rt, "when-zone-zone-0");
    assert_eq!(rt.state.input.zone, "Europe/Brussels");
}
