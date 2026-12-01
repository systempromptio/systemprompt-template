//! Back and forward: the list records each new route, steps back and
//! forward without recording, drops what was ahead when a new route is
//! taken, holds at most its cap and skips a route that can no longer be
//! shown; in the window, sessions, Home and Settings at a section are each
//! a step, and Go back and Go forward do nothing at the ends.

use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::settings::SettingsSection;

use super::super::effect::Listed;
use super::super::history::{CAP, Route, RouteHistory};
use super::super::{Event, LiveApp, Page, intents};
use super::sessions::row;
use super::{session, signed_in};

fn place(name: &str) -> Route {
    Route::Destination(name.to_owned())
}

fn visited(names: &[&str]) -> RouteHistory {
    let mut history = RouteHistory::default();
    for name in names {
        history.visit(place(name));
    }
    history
}

fn any(_: &Route) -> bool {
    true
}

#[test]
fn back_and_forward_walk_the_routes_visited() {
    let mut history = visited(&["a", "b", "c"]);
    assert_eq!(history.back(any), Some(place("b")));
    assert_eq!(history.back(any), Some(place("a")));
    assert_eq!(history.back(any), None, "nothing is behind the first");
    assert_eq!(history.current(), Some(&place("a")));
    assert_eq!(history.forward(any), Some(place("b")));
    assert_eq!(history.forward(any), Some(place("c")));
    assert_eq!(history.forward(any), None, "nothing is ahead of the last");
}

#[test]
fn the_same_route_again_records_nothing() {
    let history = visited(&["a", "a", "a"]);
    assert_eq!(history.behind(), 0);
}

#[test]
fn a_new_route_after_going_back_drops_what_was_ahead() {
    let mut history = visited(&["a", "b", "c"]);
    history.back(any);
    history.visit(place("d"));
    assert_eq!(history.ahead(), 0);
    assert_eq!(history.forward(any), None);
    assert_eq!(history.back(any), Some(place("b")));
}

#[test]
fn the_list_keeps_at_most_its_cap() {
    let names: Vec<String> = (0..CAP + 10).map(|i| format!("d{i}")).collect();
    let mut history = RouteHistory::default();
    for name in &names {
        history.visit(place(name));
    }
    assert_eq!(history.behind(), CAP);
    let mut oldest = None;
    while let Some(route) = history.back(any) {
        oldest = Some(route);
    }
    assert_eq!(
        oldest,
        Some(place(&format!("d{}", 9))),
        "the oldest steps fall off first"
    );
}

#[test]
fn a_route_that_cannot_be_shown_is_skipped() {
    let mut history = visited(&["a", "gone", "c"]);
    assert_eq!(history.back(|r| r != &place("gone")), Some(place("a")));
    assert_eq!(
        history.forward(any),
        Some(place("c")),
        "the skipped route is not kept ahead"
    );
}

fn listed() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Sessions(Ok(Listed {
        roots: vec![row(1, 10), row(2, 20), row(3, 30)],
        children: Vec::new(),
    })));
    app.take_effects();
    app
}

#[test]
fn going_back_and_forward_returns_to_each_session_and_home() {
    let mut app = listed();
    intents::frame(&mut app, FrameIntent::SelectSession(session(1)));
    intents::frame(&mut app, FrameIntent::SelectSession(session(2)));
    intents::frame(&mut app, FrameIntent::OpenHome);
    intents::frame(&mut app, FrameIntent::GoBack);
    assert_eq!(
        (app.page.clone(), app.current().cloned()),
        (Page::Session, Some(session(2)))
    );
    intents::frame(&mut app, FrameIntent::GoBack);
    assert_eq!(app.current(), Some(&session(1)));
    assert_eq!(app.history.ahead(), 2, "going back records nothing");
    intents::frame(&mut app, FrameIntent::GoForward);
    assert_eq!(app.current(), Some(&session(2)));
    intents::frame(&mut app, FrameIntent::GoForward);
    assert_eq!(app.page, Page::Home);
    intents::frame(&mut app, FrameIntent::GoForward);
    assert_eq!(app.page, Page::Home, "at the end Go forward does nothing");
}

#[test]
fn settings_at_a_section_is_a_step_of_its_own() {
    let mut app = listed();
    intents::frame(&mut app, FrameIntent::SelectSession(session(3)));
    intents::frame(&mut app, FrameIntent::About);
    assert_eq!(app.route(), Route::Settings(Some(SettingsSection::About)));
    intents::frame(&mut app, FrameIntent::GoBack);
    assert_eq!(
        (app.page.clone(), app.current().cloned()),
        (Page::Session, Some(session(3)))
    );
    intents::frame(&mut app, FrameIntent::GoForward);
    assert!(app.settings_open());
    assert_eq!(app.settings.section, Some(SettingsSection::About));
}

#[test]
fn a_route_reached_outside_the_frame_is_recorded_when_the_window_settles() {
    let mut app = listed();
    intents::frame(&mut app, FrameIntent::SelectSession(session(1)));
    app.open_settings(Some(SettingsSection::Appearance));
    app.take_effects();
    intents::frame(&mut app, FrameIntent::GoBack);
    assert_eq!(app.current(), Some(&session(1)));
    assert_eq!(app.page, Page::Session);
}
