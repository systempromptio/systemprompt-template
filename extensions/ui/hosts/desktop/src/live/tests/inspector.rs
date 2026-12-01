//! The details panel: its toggle opens it on an open session and is saved
//! with the window, does nothing with no session open, reopens an overlay
//! Escape closed in one press, and its facts are read from the session.

use systemprompt_engine::store::{AssistantMessage, Change, IdClock, UserMessage};
use systemprompt_ui_views::frame::FrameIntent;

use super::super::{Effect, Event, LiveApp, Page, Start, intents};
use super::sessions::row;
use super::{account, session, signed_in};
use systemprompt_device::view::AccountStatus;

fn open_session() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Started(Ok(row(3, 30))));
    app.take_effects();
    app
}

#[test]
fn the_details_toggle_opens_the_panel_on_a_session_and_is_saved() {
    let mut app = open_session();
    assert!(!app.inspector);
    intents::frame(&mut app, FrameIntent::ToggleInspector);
    assert!(app.inspector);
    assert!(app.inspector_drawer.is_open());
    assert!(matches!(&app.take_effects()[..], [Effect::SavePrefs(p)] if p.inspector));
    let again = LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        prefs: app.prefs(),
        ..Start::default()
    });
    assert!(again.inspector);
    intents::frame(&mut app, FrameIntent::ToggleInspector);
    assert!(!app.inspector);
    assert!(!app.inspector_drawer.is_open());
}

#[test]
fn with_no_session_open_the_toggle_does_nothing() {
    let mut app = signed_in();
    app.page = Page::Home;
    intents::frame(&mut app, FrameIntent::ToggleInspector);
    assert!(!app.inspector);
    assert!(app.take_effects().is_empty());
}

#[test]
fn an_overlay_closed_by_escape_opens_again_on_one_press() {
    let mut app = open_session();
    intents::frame(&mut app, FrameIntent::ToggleInspector);
    app.inspector_drawer.close();
    intents::frame(&mut app, FrameIntent::ToggleInspector);
    assert!(app.inspector);
    assert!(app.inspector_drawer.is_open());
}

#[test]
fn the_facts_are_read_from_the_open_session() {
    let mut app = open_session();
    let clock = IdClock::new();
    let user = UserMessage::new(&clock, session(3), "build", "claude-sonnet");
    let mut reply = AssistantMessage::new(
        &clock,
        session(3),
        user.id.clone(),
        "build",
        "claude-sonnet",
    );
    reply.usage.input = 1200;
    reply.usage.output = 34;
    reply.usage.cost_microdollars = Some(2500);
    app.on(Event::Changes(vec![
        Change::MessageUpdated(user.into()),
        Change::MessageUpdated(reply.into()),
    ]));
    let facts = app
        .detail_facts()
        .unwrap_or_else(|| panic!("a session is open"));
    assert_eq!(facts.project.as_deref(), Some("acme"));
    assert_eq!(facts.mode.as_deref(), Some("build"));
    assert_eq!(facts.tokens, Some(1234));
    assert_eq!(facts.cost_microdollars, Some(2500));
    assert!(facts.todos.is_empty());
    assert_eq!(facts.governance, app.sync_line());
}
