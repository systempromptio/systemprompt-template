//! The open sessions: a session opened joins them and is the page, a
//! started session joins them, closing the one in view moves to its
//! neighbour or Home, Ctrl+Tab steps and wraps, and they survive a
//! relaunch. Each optional destination has its chord, which opens it as its
//! own view in the centre and keeps the session for the switch.

use systemprompt_device::view::AccountStatus;
use systemprompt_engine::store::SessionId;
use systemprompt_ui_views::frame::{FrameIntent, FrameOffers, frame_key};

use super::super::destinations::notifications;
use super::super::drive::keys_of;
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

fn record(seen: &mut Vec<FrameIntent>, intent: FrameIntent) {
    seen.push(intent);
}

// Why: what a chord asks the frame for, through the window's own table.
fn chorded(spec: &str) -> Vec<FrameIntent> {
    let mut seen = Vec::new();
    for ev in keys_of(&format!(r#"{{"chord": "{spec}"}}"#)) {
        frame_key(&mut seen, &ev, FrameOffers::ALL, record);
    }
    seen
}

fn with_inbox() -> LiveApp {
    let mut app = listed();
    app.on(Event::Enabled(Some(vec![notifications::ID.to_owned()])));
    app.take_effects();
    app
}

#[test]
fn each_optional_destination_has_its_own_chord() {
    for (spec, id) in [
        ("Mod+Shift+I", notifications::ID),
        ("Mod+Shift+D", "drive"),
        ("Mod+Shift+B", "brain"),
        ("Mod+Shift+L", "governance"),
    ] {
        assert_eq!(
            chorded(spec),
            vec![FrameIntent::OpenDestination(id.to_owned())],
            "{spec}"
        );
    }
}

#[test]
fn no_chord_targets_a_destination_that_does_not_exist() {
    assert!(
        chorded("Mod+Shift+A").is_empty(),
        "the dock's Always allow keeps its key"
    );
}

#[test]
fn the_inbox_chord_opens_the_inbox_in_the_centre_and_keeps_the_session() {
    let mut app = with_inbox();
    open(&mut app, 1);
    for intent in chorded("Mod+Shift+I") {
        intents::frame(&mut app, intent);
    }
    assert!(notifications::is_open(&app));
    assert_eq!(
        app.page,
        Page::Section(systemprompt_ui_views::frame::work::DestinationView::Inbox)
    );
    assert_eq!(app.current(), Some(&session(1)));
}

// Why: the sidebar marks what the centre shows: the destination while its
// own view is there, and the session again, beside the destination, once
// the switch puts the conversation back.
#[test]
fn the_sidebar_marks_the_destination_then_the_session_beside_it() {
    let mut app = with_inbox();
    open(&mut app, 1);
    assert!(!app.destinations().iter().any(|d| d.selected));
    intents::frame(
        &mut app,
        FrameIntent::OpenDestination(notifications::ID.to_owned()),
    );
    assert_eq!(app.current(), Some(&session(1)));
    assert!(
        app.destinations()
            .iter()
            .any(|d| d.id == notifications::ID && d.selected)
    );
    assert!(!app.open_sessions(None).iter().any(|o| o.selected));
    super::super::work::show_section(
        &mut app,
        systemprompt_ui_views::frame::work::DestinationView::Inbox,
        systemprompt_ui_views::frame::work::SectionMode::Chat,
    );
    assert!(
        app.destinations()
            .iter()
            .any(|d| d.id == notifications::ID && d.selected)
    );
    assert!(
        app.open_sessions(None)
            .iter()
            .any(|o| o.id == session(1) && o.selected)
    );
}

#[test]
fn opening_a_session_adds_its_tab_once_and_shows_it() {
    let mut app = listed();
    open(&mut app, 1);
    open(&mut app, 2);
    open(&mut app, 1);
    assert_eq!(app.opened.ids(), [session(1), session(2)]);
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
    intents::frame(&mut app, FrameIntent::SelectSession(session(1)));
    assert_eq!(app.page, Page::Session);
}

#[test]
fn closing_the_open_tab_moves_to_its_neighbour_then_home() {
    let mut app = listed();
    open(&mut app, 1);
    open(&mut app, 2);
    open(&mut app, 3);
    open(&mut app, 2);
    intents::frame(&mut app, FrameIntent::CloseSession(session(2)));
    assert_eq!(app.opened.ids(), [session(1), session(3)]);
    assert_eq!(app.current(), Some(&session(3)));
    intents::frame(&mut app, FrameIntent::CloseSession(session(1)));
    assert_eq!(app.current(), Some(&session(3)));
    intents::frame(&mut app, FrameIntent::CloseSession(session(3)));
    assert_eq!(app.opened.ids(), []);
    assert!(app.open.is_none());
    assert_eq!(app.page, Page::Home);
}

#[test]
fn the_open_sessions_are_listed_in_the_order_ctrl_tab_walks() {
    let mut app = listed();
    open(&mut app, 2);
    open(&mut app, 1);
    let listed: Vec<SessionId> = app
        .open_sessions(Some("acme"))
        .into_iter()
        .map(|o| o.id)
        .collect();
    assert_eq!(listed, vec![session(2), session(1)]);
    intents::frame(&mut app, FrameIntent::OpenHome);
    assert!(
        app.open_sessions(None).iter().all(|o| !o.selected),
        "Home is the page"
    );
}

#[test]
fn the_tab_chords_step_through_the_tabs_and_wrap() {
    let mut app = listed();
    open(&mut app, 1);
    open(&mut app, 2);
    intents::frame(&mut app, FrameIntent::NextOpenSession);
    assert_eq!(app.current(), Some(&session(1)));
    intents::frame(&mut app, FrameIntent::PrevOpenSession);
    assert_eq!(app.current(), Some(&session(2)));
}

#[test]
fn a_new_session_has_no_tab_until_it_starts() {
    let mut app = listed();
    intents::frame(&mut app, FrameIntent::NewSession);
    assert_eq!(app.opened.ids(), []);
    assert_eq!(app.page, Page::Session);
    app.on(Event::Started(Ok(row(4, 40))));
    assert_eq!(app.opened.ids(), [session(4)]);
    assert_eq!(app.current(), Some(&session(4)));
}

#[test]
fn the_tabs_survive_a_relaunch_and_drop_sessions_that_are_gone() {
    let mut app = listed();
    open(&mut app, 1);
    open(&mut app, 2);
    let prefs = app.prefs();
    assert_eq!(
        prefs.tabs,
        vec![
            session(1).as_str().to_owned(),
            session(2).as_str().to_owned()
        ]
    );
    let mut again = LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        project: Some("/work/acme".into()),
        prefs,
        default_instance: None,
        ..Start::default()
    });
    let restored: Vec<SessionId> = vec![session(1), session(2)];
    assert_eq!(again.opened.ids(), restored);
    again.on(Event::Sessions(Ok(Listed {
        roots: vec![row(2, 20)],
        children: Vec::new(),
    })));
    assert_eq!(again.opened.ids(), [session(2)]);
}
