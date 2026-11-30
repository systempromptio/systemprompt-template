//! The tabs: a session opened gets a tab and the page, a started session
//! takes its tab, closing the open tab moves to its neighbour or Home, the
//! tab chords step and wrap, and the tabs survive a relaunch.

use systemprompt_device::view::AccountStatus;
use systemprompt_engine::store::SessionId;
use systemprompt_ui_views::frame::FrameIntent;

use super::super::effect::Listed;
use super::super::{Event, LiveApp, Page, Start, intents};
use super::sessions::row;
use super::{account, session, signed_in};

fn listed() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Sessions(Ok(Listed {
        roots: vec![row(1, 10), row(2, 20), row(3, 30)],
        children: Vec::new(),
    })));
    app.take_effects();
    app
}

fn open(app: &mut LiveApp, n: u64) {
    intents::frame(app, FrameIntent::SelectSession(session(n)));
}

#[test]
fn opening_a_session_adds_its_tab_once_and_shows_it() {
    let mut app = listed();
    open(&mut app, 1);
    open(&mut app, 2);
    open(&mut app, 1);
    assert_eq!(app.tabs, vec![session(1), session(2)]);
    assert_eq!(app.current(), Some(&session(1)));
    assert_eq!(app.page, Page::Session);
}

#[test]
fn home_shows_over_the_open_tab_and_selecting_a_tab_returns_to_it() {
    let mut app = listed();
    open(&mut app, 1);
    intents::frame(&mut app, FrameIntent::OpenHome);
    assert_eq!(app.page, Page::Home);
    assert_eq!(app.current(), Some(&session(1)));
    intents::frame(&mut app, FrameIntent::SelectTab(session(1)));
    assert_eq!(app.page, Page::Session);
}

#[test]
fn closing_the_open_tab_moves_to_its_neighbour_then_home() {
    let mut app = listed();
    open(&mut app, 1);
    open(&mut app, 2);
    open(&mut app, 3);
    open(&mut app, 2);
    intents::frame(&mut app, FrameIntent::CloseTab(session(2)));
    assert_eq!(app.tabs, vec![session(1), session(3)]);
    assert_eq!(app.current(), Some(&session(3)));
    intents::frame(&mut app, FrameIntent::CloseTab(session(1)));
    assert_eq!(app.current(), Some(&session(3)));
    intents::frame(&mut app, FrameIntent::CloseTab(session(3)));
    assert!(app.tabs.is_empty());
    assert!(app.open.is_none());
    assert_eq!(app.page, Page::Home);
}

#[test]
fn the_tab_chords_step_through_the_tabs_and_wrap() {
    let mut app = listed();
    open(&mut app, 1);
    open(&mut app, 2);
    intents::frame(&mut app, FrameIntent::NextTab);
    assert_eq!(app.current(), Some(&session(1)));
    intents::frame(&mut app, FrameIntent::PreviousTab);
    assert_eq!(app.current(), Some(&session(2)));
}

#[test]
fn a_new_session_has_no_tab_until_it_starts() {
    let mut app = listed();
    intents::frame(&mut app, FrameIntent::NewSession);
    assert!(app.tabs.is_empty());
    assert_eq!(app.page, Page::Session);
    app.on(Event::Started(Ok(row(4, 40))));
    assert_eq!(app.tabs, vec![session(4)]);
    assert_eq!(app.current(), Some(&session(4)));
}

#[test]
fn the_tabs_survive_a_relaunch_and_drop_sessions_that_are_gone() {
    let mut app = listed();
    open(&mut app, 1);
    open(&mut app, 2);
    let prefs = app.prefs();
    assert_eq!(prefs.tabs, vec![session(1).as_str().to_owned(), session(2).as_str().to_owned()]);
    let mut again = LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        project: Some("/work/acme".into()),
        prefs,
        default_instance: None,
        ..Start::default()
    });
    let restored: Vec<SessionId> = vec![session(1), session(2)];
    assert_eq!(again.tabs, restored);
    again.on(Event::Sessions(Ok(Listed {
        roots: vec![row(2, 20)],
        children: Vec::new(),
    })));
    assert_eq!(again.tabs, vec![session(2)]);
}
