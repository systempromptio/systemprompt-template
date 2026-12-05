//! The badge as drawn: the refresh control always there, disabled while a
//! read runs or where it cannot, and pressing it calls back.

use super::{Fresh, FreshnessBadge};
use crate::locale::Locale;
use crate::row_editor::harness::{click, field, find, has, node, runtime, tokens};
use crate::size_class::SizeClass;
use crate::theme::rune::{Cx, El};

struct State {
    fresh: Fresh,
    size: SizeClass,
    refreshed: u32,
}

fn view(state: &State, _: &mut Cx<State>) -> El {
    let mut badge = FreshnessBadge::new("b", state.fresh).at("09:26");
    if state.fresh == Fresh::Failed {
        badge = badge.reason("The server did not answer");
    }
    badge.build::<State>(tokens(), state.size, Locale::En, |s| s.refreshed += 1)
}

fn state(fresh: Fresh, size: SizeClass) -> State {
    State {
        fresh,
        size,
        refreshed: 0,
    }
}

#[test]
fn the_line_and_the_control_are_drawn_in_every_state_and_size() {
    for size in [SizeClass::Compact, SizeClass::Regular, SizeClass::Wide] {
        for fresh in [
            Fresh::Never,
            Fresh::Current,
            Fresh::Stale,
            Fresh::Refreshing,
            Fresh::Failed,
            Fresh::Withheld,
        ] {
            let tree = runtime(state(fresh, size), view).accessibility_json();
            assert!(find(&tree, "b-line").is_some(), "{fresh:?} {size:?}");
            assert!(find(&tree, "b-refresh").is_some(), "{fresh:?} {size:?}");
        }
    }
}

#[test]
fn the_line_reads_whole() {
    let tree = runtime(state(Fresh::Current, SizeClass::Regular), view).accessibility_json();
    assert_eq!(
        field(node(&tree, "b-line"), "name"),
        Some("Data from 09:26")
    );
}

#[test]
fn refresh_is_disabled_while_refreshing_and_when_withheld() {
    for fresh in [Fresh::Refreshing, Fresh::Withheld] {
        let tree = runtime(state(fresh, SizeClass::Regular), view).accessibility_json();
        assert!(has(node(&tree, "b-refresh"), "disabled"), "{fresh:?}");
    }
    for fresh in [Fresh::Current, Fresh::Stale, Fresh::Failed, Fresh::Never] {
        let tree = runtime(state(fresh, SizeClass::Regular), view).accessibility_json();
        assert!(!has(node(&tree, "b-refresh"), "disabled"), "{fresh:?}");
    }
}

#[test]
fn pressing_refresh_calls_back() {
    let mut rt = runtime(state(Fresh::Stale, SizeClass::Regular), view);
    click(&mut rt, "b-refresh");
    assert_eq!(rt.state.refreshed, 1);
}

#[test]
fn a_disabled_refresh_does_not_call_back() {
    let mut rt = runtime(state(Fresh::Refreshing, SizeClass::Compact), view);
    click(&mut rt, "b-refresh");
    assert_eq!(rt.state.refreshed, 0);
}

#[test]
fn a_failure_shows_its_reason() {
    let tree = runtime(state(Fresh::Failed, SizeClass::Regular), view).accessibility_json();
    assert_eq!(
        field(node(&tree, "b-reason"), "name"),
        Some("The server did not answer")
    );
    let ok = runtime(state(Fresh::Current, SizeClass::Regular), view).accessibility_json();
    assert!(find(&ok, "b-reason").is_none());
}
