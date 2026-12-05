//! Retry on a failed reply: the prompt it answered goes again through the
//! composer's send, and a draft the person is writing is never replaced.

use systemprompt_engine::run::RunStatus;
use systemprompt_engine::store::IdClock;
use systemprompt_models::session::{
    AssistantMessage, Message, MessageWithParts, Part, PartBody, UserMessage,
};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::transcript::{RowRef, TranscriptIntent};

use super::super::effect::{Listed, Loaded};
use super::super::{Effect, Event, LiveApp, intents};
use super::sessions::row;
use super::{session, signed_in};

const PROMPT: &str = "Summarise the open issues.";

fn failed_reply() -> (LiveApp, String) {
    let clock = IdClock::new();
    let user = UserMessage::new(&clock, session(2), "build", "claude-sonnet");
    let body = PartBody::Text {
        text: PROMPT.to_owned(),
        synthetic: false,
    };
    let parts = vec![Part::new(&clock, session(2), user.id.clone(), body)];
    let reply = AssistantMessage::new(
        &clock,
        session(2),
        user.id.clone(),
        "build",
        "claude-sonnet",
    );
    let reply_id = reply.id.as_str().to_owned();
    let messages = vec![
        MessageWithParts {
            message: Message::User(user),
            parts,
        },
        MessageWithParts {
            message: Message::Assistant(reply),
            parts: Vec::new(),
        },
    ];
    let mut app = signed_in();
    app.on(Event::Sessions(Ok(Listed {
        roots: vec![row(2, 20)],
        children: Vec::new(),
    })));
    intents::frame(&mut app, FrameIntent::SelectSession(session(2)));
    app.on(Event::Loaded {
        id: session(2),
        result: Ok(Loaded {
            session: Some(row(2, 20)),
            messages,
            permissions: Vec::new(),
            questions: Vec::new(),
            status: RunStatus::Idle,
        }),
    });
    app.take_effects();
    (app, reply_id)
}

#[test]
fn the_live_window_offers_retry_on_a_failed_reply() {
    let (app, _) = failed_reply();
    assert!(app.transcript.retry);
}

#[test]
fn retry_sends_the_prompt_the_reply_answered() {
    let (mut app, reply) = failed_reply();
    intents::transcript(&mut app, TranscriptIntent::Retry(RowRef(reply)));
    let sent: Vec<String> = app
        .take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::Send { outgoing, .. } => Some(outgoing.submission.text),
            _ => None,
        })
        .collect();
    assert_eq!(sent, vec![PROMPT.to_owned()]);
}

#[test]
fn retry_keeps_a_draft_the_person_is_writing() {
    let (mut app, reply) = failed_reply();
    app.composer.draft = TextEdit::new("Something else");
    intents::transcript(&mut app, TranscriptIntent::Retry(RowRef(reply)));
    assert!(
        !app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Send { .. }))
    );
    assert_eq!(app.composer.draft.text, "Something else");
}
