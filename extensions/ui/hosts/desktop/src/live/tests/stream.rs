//! A reply as it streams in: each store change is drawn as it lands, in the
//! order the engine commits them (the message, its part, then the deltas),
//! and a change the window cannot place reads the session again at once,
//! one read at a time (NF-26).

use std::collections::BTreeMap;

use systemprompt_engine::run::{EngineEvent, RunStatus};
use systemprompt_engine::store::{Change, IdClock};
use systemprompt_models::session::{
    AssistantMessage, MessageWithParts, Part, PartBody, UserMessage,
};

use super::super::edits::EditsEffect;
use super::super::effect::Loaded;
use super::super::stream::note_first_tokens;
use super::super::{Effect, Event, LiveApp, OpenSession};
use super::sessions::row;
use super::{session, signed_in};

const AGENT: &str = "build";
const MODEL: &str = "claude-sonnet";

struct Turn {
    user: UserMessage,
    reply: AssistantMessage,
    text: Part,
}

fn turn(first: &str) -> Turn {
    let clock = IdClock::new();
    let user = UserMessage::new(&clock, session(4), AGENT, MODEL);
    let reply = AssistantMessage::new(&clock, session(4), user.id.clone(), AGENT, MODEL);
    let body = PartBody::Text {
        text: first.to_owned(),
        synthetic: false,
    };
    let text = Part::new(&clock, session(4), reply.id.clone(), body);
    Turn { user, reply, text }
}

impl Turn {
    fn delta(&self, delta: &str, len: usize) -> Change {
        Change::PartDelta {
            session_id: session(4),
            message_id: self.reply.id.clone(),
            part_id: self.text.id.clone(),
            delta: delta.to_owned(),
            len,
        }
    }
}

fn running() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Started(Ok(row(4, 40))));
    app.on(Event::Engine(vec![EngineEvent::Status {
        session: session(4),
        status: RunStatus::Busy,
    }]));
    app
}

fn drawn(app: &LiveApp) -> String {
    app.open
        .as_ref()
        .and_then(|o| o.messages.last())
        .and_then(|m| m.parts.last())
        .and_then(|p| p.body.text())
        .unwrap_or_default()
        .to_owned()
}

// Why: the open session's changed files are read once, with the first
// store change that reaches it; a delta never reads them again.
fn read_changes(effect: &Effect) -> bool {
    matches!(effect, Effect::Edits(EditsEffect::ReadChanges(id)) if *id == session(4))
}

// Why: the working pane follows the open session in every `take_effects`
// (its artifacts are read, its binding sent); a stream's reads are what
// these tests hold.
fn taken(app: &mut LiveApp) -> Vec<Effect> {
    app.take_effects()
        .into_iter()
        .filter(|e| !matches!(e, Effect::Work(_)))
        .collect()
}

fn awaiting(app: &LiveApp) -> bool {
    app.open.as_ref().is_some_and(OpenSession::awaiting_reply)
}

#[test]
fn a_reply_is_drawn_delta_by_delta_while_the_run_goes_on() {
    let mut app = running();
    let turn = turn("Hel");
    assert!(awaiting(&app));
    app.on(Event::Changes(vec![Change::MessageUpdated(
        turn.user.clone().into(),
    )]));
    app.on(Event::Changes(vec![Change::MessageUpdated(
        turn.reply.clone().into(),
    )]));
    assert!(awaiting(&app));
    app.on(Event::Changes(vec![Change::PartUpdated(turn.text.clone())]));
    assert_eq!(drawn(&app), "Hel");
    assert!(!awaiting(&app));
    let first = app.transcript.rows.clone();
    app.on(Event::Changes(vec![
        turn.delta("lo", 5),
        turn.delta(" there", 11),
    ]));
    assert_eq!(drawn(&app), "Hello there");
    assert_ne!(app.transcript.rows, first);
    assert!(app.open.as_ref().is_some_and(|o| !o.stale));
    assert!(matches!(&taken(&mut app)[..], [read] if read_changes(read)));
}

#[test]
fn a_delta_for_a_part_not_held_reads_the_session_again_at_once_and_once() {
    let mut app = running();
    let turn = turn("Hello");
    app.on(Event::Changes(vec![
        Change::MessageUpdated(turn.user.clone().into()),
        Change::MessageUpdated(turn.reply.clone().into()),
    ]));
    app.on(Event::Changes(vec![
        turn.delta("lo", 5),
        turn.delta(" th", 8),
    ]));
    assert!(
        matches!(&taken(&mut app)[..], [read, Effect::Load(id)] if read_changes(read) && *id == session(4))
    );
    app.on(Event::Changes(vec![turn.delta("ere", 11)]));
    assert_eq!(taken(&mut app).len(), 0);
    let read = Loaded {
        session: None,
        messages: vec![
            MessageWithParts {
                message: turn.user.clone().into(),
                parts: Vec::new(),
            },
            MessageWithParts {
                message: turn.reply.clone().into(),
                parts: vec![turn.text.clone()],
            },
        ],
        permissions: Vec::new(),
        questions: Vec::new(),
        status: RunStatus::Busy,
    };
    app.on(Event::Loaded {
        id: session(4),
        result: Ok(read),
    });
    assert_eq!(drawn(&app), "Hello");
    app.on(Event::Changes(vec![turn.delta(" there", 11)]));
    assert_eq!(drawn(&app), "Hello there");
    assert_eq!(taken(&mut app).len(), 0);
    // Why: the read was taken mid-run, so the finished session is read once
    // more and whatever fell around the first read is put right.
    app.on(Event::Engine(vec![EngineEvent::Status {
        session: session(4),
        status: RunStatus::Idle,
    }]));
    assert!(matches!(&taken(&mut app)[..], [Effect::Load(id)] if *id == session(4)));
}

#[test]
fn a_part_of_a_message_not_held_reads_the_session_again() {
    let mut app = running();
    let turn = turn("Hello");
    app.on(Event::Changes(vec![Change::PartUpdated(turn.text)]));
    assert!(
        matches!(&taken(&mut app)[..], [Effect::Load(id), read] if *id == session(4) && read_changes(read))
    );
}

#[test]
fn the_first_token_is_timed_when_a_running_reply_first_carries_something() {
    let mut app = running();
    let turn = turn("Hel");
    let id = turn.reply.id.as_str().to_owned();
    app.on(Event::Changes(vec![
        Change::MessageUpdated(turn.user.clone().into()),
        Change::MessageUpdated(turn.reply.clone().into()),
    ]));
    assert!(app.first_tokens.is_empty(), "a reply with no part yet");
    app.on(Event::Changes(vec![Change::PartUpdated(turn.text.clone())]));
    let first = app.first_tokens.get(&id).copied();
    assert!(first.is_some_and(|ms| ms >= 0), "{first:?}");
    app.on(Event::Changes(vec![turn.delta("lo", 5)]));
    assert_eq!(app.first_tokens.get(&id).copied(), first, "timed once");
}

#[test]
fn a_first_token_is_measured_from_the_reply_s_start_and_never_for_a_finished_one() {
    let started = 1_700_000_000_000;
    let live = turn("Hel");
    let mut reply = live.reply.clone();
    reply.created_at = started;
    let empty = MessageWithParts {
        message: reply.clone().into(),
        parts: Vec::new(),
    };
    let begun = MessageWithParts {
        message: reply.clone().into(),
        parts: vec![live.text],
    };
    let mut seen = BTreeMap::new();
    note_first_tokens(&mut seen, &[empty], started + 900);
    assert_eq!(seen.len(), 0);
    note_first_tokens(&mut seen, std::slice::from_ref(&begun), started + 1_500);
    note_first_tokens(&mut seen, std::slice::from_ref(&begun), started + 9_000);
    assert_eq!(seen.get(reply.id.as_str()), Some(&1_500));

    let done = turn("Hello");
    let mut read = done.reply.clone();
    read.created_at = started;
    read.completed_at = Some(started + 2_000);
    let history = MessageWithParts {
        message: read.into(),
        parts: vec![done.text],
    };
    note_first_tokens(&mut seen, &[history], started + 60_000);
    assert_eq!(seen.len(), 1, "a reply read from history has no figure");
}
