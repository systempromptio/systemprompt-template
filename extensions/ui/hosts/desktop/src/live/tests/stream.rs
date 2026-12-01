//! A reply as it streams in: each store change is drawn as it lands, in the
//! order the engine commits them (the message, its part, then the deltas),
//! and a change the window cannot place reads the session again at once,
//! one read at a time (NF-26).

use systemprompt_engine::run::{EngineEvent, RunStatus};
use systemprompt_engine::store::{
    AssistantMessage, Change, IdClock, MessageWithParts, Part, PartBody, UserMessage,
};

use super::super::edits::EditsEffect;
use super::super::effect::Loaded;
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
    fn delta(&self, delta: &str) -> Change {
        Change::PartDelta {
            session_id: session(4),
            message_id: self.reply.id.clone(),
            part_id: self.text.id.clone(),
            delta: delta.to_owned(),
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
    app.on(Event::Changes(vec![turn.delta("lo"), turn.delta(" there")]));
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
    app.on(Event::Changes(vec![turn.delta("lo"), turn.delta(" th")]));
    assert!(
        matches!(&taken(&mut app)[..], [read, Effect::Load(id)] if read_changes(read) && *id == session(4))
    );
    app.on(Event::Changes(vec![turn.delta("ere")]));
    assert!(taken(&mut app).is_empty());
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
    app.on(Event::Changes(vec![turn.delta(" there")]));
    assert_eq!(drawn(&app), "Hello there");
    assert!(taken(&mut app).is_empty());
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
    app.on(Event::Changes(vec![Change::PartUpdated(turn.text.clone())]));
    assert!(
        matches!(&taken(&mut app)[..], [Effect::Load(id), read] if *id == session(4) && read_changes(read))
    );
}
