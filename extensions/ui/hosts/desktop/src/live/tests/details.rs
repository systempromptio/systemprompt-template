//! The session's details in the working pane: the pane's toggle opens an
//! empty pane on them and is saved with the window, the session header's
//! change summary opens them, and their facts are read from the session.

use systemprompt_device::view::AccountStatus;
use systemprompt_engine::store::{Change, IdClock};
use systemprompt_models::session::{AssistantMessage, UserMessage};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};

use super::super::{Effect, Event, LiveApp, Start, intents};
use super::work_pane::open_session;
use super::{account, session, signed_in};

#[test]
fn the_pane_toggle_opens_on_the_session_s_details_and_is_saved() {
    let mut app = open_session();
    assert!(!app.work.side.open);
    intents::frame(&mut app, FrameIntent::Work(WorkIntent::TogglePane));
    assert!(app.work.side.open);
    assert_eq!(
        app.work.pane.current(),
        Some(&WorkSubject::SessionDetails {
            session: session(3)
        })
    );
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::SavePrefs(p) if p.work.is_some_and(|w| w.pane_open)))
    );
    let again = LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        prefs: app.prefs(),
        ..Start::default()
    });
    assert!(again.work.side.open);
    intents::frame(&mut app, FrameIntent::Work(WorkIntent::TogglePane));
    assert!(!app.work.side.open);
}

#[test]
fn with_no_session_open_the_toggle_opens_an_empty_pane() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::Work(WorkIntent::TogglePane));
    assert!(app.work.side.open);
    assert!(app.work.pane.is_empty());
}

#[test]
fn the_change_summary_opens_the_details_in_the_pane() {
    let mut app = open_session();
    let details = WorkSubject::SessionDetails {
        session: session(3),
    };
    intents::frame(
        &mut app,
        FrameIntent::Work(WorkIntent::Open(details.clone())),
    );
    assert!(app.work.side.open);
    assert_eq!(app.work.pane.current(), Some(&details));
    assert!(app.work.pane.bound().is_none(), "the details bind nothing");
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
    assert_eq!(facts.todos.len(), 0);
    assert_eq!(facts.governance, app.sync_line());
}
