//! The session menu's actions and copying a message: compact goes to the
//! engine at once, delete only once confirmed, a deleted session leaves the
//! list, its tab and the window, a failure on the open session is named in
//! the composer, and a copy takes the message's own text only.

use systemprompt_engine::run::RunStatus;
use systemprompt_engine::store::{
    AssistantMessage, IdClock, Message, MessageWithParts, Part, PartBody, UserMessage,
};
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::composer::SendPhase;
use systemprompt_ui_views::frame::{FrameIntent, MenuPlace, SessionMenuAction};
use systemprompt_ui_views::transcript::{RowRef, TranscriptIntent};

use super::super::clipboard::message_text;
use super::super::effect::{Listed, Loaded};
use super::super::{Effect, Event, LiveApp, Page, SessionAction, intents, session_menu};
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
    app.on(Event::Deleted {
        id: session(2),
        result: Ok(true),
    });
    assert!(!app.sessions.contains(&session(2)));
    assert!(!app.opened.contains(&session(2)));
    assert_eq!(app.current(), Some(&session(1)));
    assert_eq!(app.drafts.get(Some(&session(2))), "");
    app.on(Event::Deleted {
        id: session(1),
        result: Ok(false),
    });
    assert!(app.open.is_none());
    assert_eq!(app.page, Page::Home);
}

#[test]
fn a_failure_on_the_open_session_is_named_in_the_composer() {
    let mut app = listed_and_open();
    app.on(Event::Compacted {
        id: session(2),
        result: Err("the run is busy".to_owned()),
    });
    assert!(matches!(&app.composer.phase, SendPhase::Failed { cause } if cause.contains("busy")));
    app.on(Event::Deleted {
        id: session(1),
        result: Err("locked".to_owned()),
    });
    assert!(app.sessions.contains(&session(1)));
}

#[test]
fn a_copy_takes_the_message_own_text_only() {
    let mut app = listed_and_open();
    let clock = IdClock::new();
    let user = UserMessage::new(&clock, session(2), "build", "claude-sonnet");
    let reply = AssistantMessage::new(
        &clock,
        session(2),
        user.id.clone(),
        "build",
        "claude-sonnet",
    );
    let text = |t: &str, synthetic: bool| {
        Part::new(
            &clock,
            session(2),
            reply.id.clone(),
            PartBody::Text {
                text: t.to_owned(),
                synthetic,
            },
        )
    };
    let parts = vec![
        text("First.", false),
        text("added by the engine", true),
        text("Second.", false),
    ];
    let id = reply.id.as_str().to_owned();
    let loaded = Loaded {
        session: None,
        messages: vec![MessageWithParts {
            message: Message::Assistant(reply),
            parts,
        }],
        permissions: Vec::new(),
        questions: Vec::new(),
        status: RunStatus::Idle,
    };
    app.on(Event::Loaded {
        id: session(2),
        result: Ok(loaded),
    });
    assert_eq!(
        message_text(&app, &id).as_deref(),
        Some("First.\n\nSecond.")
    );
    assert!(message_text(&app, "msg_missing").is_none());
}

#[test]
fn the_views_menu_routes_through_the_frame_intents() {
    let mut app = listed_and_open();
    app.session_menu = Some(MenuPlace::Row.key(&session(1)));
    intents::frame(
        &mut app,
        FrameIntent::SessionAction(session(1), SessionMenuAction::Compact),
    );
    assert!(matches!(&app.take_effects()[..], [Effect::Compact(id)] if *id == session(1)));
    intents::frame(
        &mut app,
        FrameIntent::SessionAction(session(1), SessionMenuAction::Delete),
    );
    assert_eq!(app.confirm_delete, Some(session(1)));
    intents::frame(&mut app, FrameIntent::CancelDelete);
    assert!(app.confirm_delete.is_none());
    intents::frame(
        &mut app,
        FrameIntent::SessionAction(session(1), SessionMenuAction::Delete),
    );
    intents::frame(&mut app, FrameIntent::ConfirmDelete);
    assert!(matches!(&app.take_effects()[..], [Effect::Delete(id)] if *id == session(1)));
}

#[test]
fn the_confirmation_is_drawn_only_while_a_delete_waits() {
    let mut app = listed_and_open();
    let t = current().tokens(false);
    let mut layer = Vec::new();
    session_menu::delete_confirmation(&app, t, &mut layer);
    assert!(layer.is_empty());
    app.session_action(session(2), SessionAction::Delete);
    session_menu::delete_confirmation(&app, t, &mut layer);
    assert!(!layer.is_empty());
}

#[test]
fn close_others_keeps_the_tab_it_was_asked_from_and_opens_it() {
    let mut app = listed_and_open();
    intents::frame(&mut app, FrameIntent::CloseOtherSessions(session(1)));
    assert_eq!(app.opened.ids(), [session(1)]);
    assert_eq!(app.current(), Some(&session(1)));
    assert_eq!(app.page, Page::Session);
}

#[test]
fn copy_puts_the_message_on_the_clipboard_and_reads_copied_a_moment() {
    let mut app = listed_and_open();
    let clock = IdClock::new();
    let user = UserMessage::new(&clock, session(2), "build", "claude-sonnet");
    let id = user.id.as_str().to_owned();
    let body = PartBody::Text {
        text: "Ship it.".to_owned(),
        synthetic: false,
    };
    let parts = vec![Part::new(&clock, session(2), user.id.clone(), body)];
    let loaded = Loaded {
        session: None,
        messages: vec![MessageWithParts {
            message: Message::User(user),
            parts,
        }],
        permissions: Vec::new(),
        questions: Vec::new(),
        status: RunStatus::Idle,
    };
    app.on(Event::Loaded {
        id: session(2),
        result: Ok(loaded),
    });
    app.take_effects();
    assert!(
        app.transcript.message_actions,
        "the live window offers message actions"
    );
    intents::transcript(&mut app, TranscriptIntent::CopyMessage(RowRef(id.clone())));
    assert_eq!(app.transcript.copied.as_deref(), Some(id.as_str()));
    let effects = app.take_effects();
    assert!(
        matches!(&effects[..], [Effect::Copy(text), Effect::ForgetCopied(_)] if text == "Ship it.")
    );
    app.on(Event::CopiedElapsed(id));
    assert!(app.transcript.copied.is_none());
}
