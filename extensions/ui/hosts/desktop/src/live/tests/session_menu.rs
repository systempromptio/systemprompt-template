//! The session menu's actions and copying a message: compact goes to the
//! engine at once, delete only once confirmed, a deleted session leaves the
//! list, its tab and the window, a failure on the open session is named in
//! the composer, and a copy takes the message's own text only.

use systemprompt_engine::run::RunStatus;
use systemprompt_engine::store::{
    AssistantMessage, IdClock, Message, MessageWithParts, Part, PartBody, UserMessage,
};
use systemprompt_ui_views::composer::SendPhase;
use systemprompt_ui_views::frame::FrameIntent;

use super::super::clipboard::message_text;
use super::super::effect::{Listed, Loaded};
use super::super::{Effect, Event, LiveApp, Page, SessionAction, intents};
use super::sessions::row;
use super::{session, signed_in};

fn listed_and_open() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Sessions(Ok(Listed {
        roots: vec![row(1, 10), row(2, 20)],
        children: Vec::new(),
    })));
    intents::frame(&mut app, FrameIntent::SelectSession(session(1)));
    intents::frame(&mut app, FrameIntent::SelectSession(session(2)));
    app.take_effects();
    app
}

#[test]
fn compact_goes_to_the_engine_at_once() {
    let mut app = listed_and_open();
    app.session_action(session(2), SessionAction::Compact);
    assert!(matches!(&app.take_effects()[..], [Effect::Compact(id)] if *id == session(2)));
}

#[test]
fn delete_waits_for_confirmation_and_can_be_cancelled() {
    let mut app = listed_and_open();
    app.session_action(session(2), SessionAction::Delete);
    assert_eq!(app.confirm_delete, Some(session(2)));
    assert!(app.take_effects().is_empty());
    app.cancel_delete();
    app.confirm_delete();
    assert!(app.take_effects().is_empty());
    app.session_action(session(2), SessionAction::Delete);
    app.confirm_delete();
    assert!(app.confirm_delete.is_none());
    assert!(matches!(&app.take_effects()[..], [Effect::Delete(id)] if *id == session(2)));
}

#[test]
fn a_deleted_open_session_leaves_the_list_its_tab_and_the_window() {
    let mut app = listed_and_open();
    app.composer.draft = systemprompt_ui_views::components::theme::rune::TextEdit::new("unsent");
    app.on(Event::Deleted { id: session(2), result: Ok(true) });
    assert!(!app.sessions.contains(&session(2)));
    assert!(!app.tabs.contains(&session(2)));
    assert_eq!(app.current(), Some(&session(1)));
    assert_eq!(app.drafts.get(Some(&session(2))), "");
    app.on(Event::Deleted { id: session(1), result: Ok(false) });
    assert!(app.open.is_none());
    assert_eq!(app.page, Page::Home);
}

#[test]
fn a_failure_on_the_open_session_is_named_in_the_composer() {
    let mut app = listed_and_open();
    app.on(Event::Compacted { id: session(2), result: Err("the run is busy".to_owned()) });
    assert!(matches!(&app.composer.phase, SendPhase::Failed { cause } if cause.contains("busy")));
    app.on(Event::Deleted { id: session(1), result: Err("locked".to_owned()) });
    assert!(app.sessions.contains(&session(1)));
}

#[test]
fn a_copy_takes_the_message_own_text_only() {
    let mut app = listed_and_open();
    let clock = IdClock::new();
    let user = UserMessage::new(&clock, session(2), "build", "claude-sonnet");
    let reply = AssistantMessage::new(&clock, session(2), user.id.clone(), "build", "claude-sonnet");
    let text = |t: &str, synthetic: bool| {
        Part::new(&clock, session(2), reply.id.clone(), PartBody::Text { text: t.to_owned(), synthetic })
    };
    let parts = vec![text("First.", false), text("added by the engine", true), text("Second.", false)];
    let id = reply.id.as_str().to_owned();
    let loaded = Loaded {
        session: None,
        messages: vec![MessageWithParts { message: Message::Assistant(reply), parts }],
        permissions: Vec::new(),
        questions: Vec::new(),
        status: RunStatus::Idle,
    };
    app.on(Event::Loaded { id: session(2), result: Ok(loaded) });
    assert_eq!(message_text(&app, &id).as_deref(), Some("First.\n\nSecond."));
    assert!(message_text(&app, "msg_missing").is_none());
}
