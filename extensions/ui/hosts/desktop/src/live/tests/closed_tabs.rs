//! Reopen closed session: the model gives the most recent first, keeps a
//! session once, holds at most its cap and skips a session that no longer
//! exists; in the window, Close and Close others feed it and Reopen opens
//! the last one closed.

use systemprompt_ui_views::frame::{FrameIntent, Landing, OpenSessions};

use super::super::effect::Listed;
use super::super::{Event, LiveApp, intents};
use super::sessions::row;
use super::{session, signed_in};

fn closed(ns: &[u64]) -> OpenSessions {
    let mut opened: OpenSessions = ns.iter().map(|n| session(*n)).collect();
    for n in ns {
        opened.close(&session(*n), None);
    }
    opened
}

#[test]
fn the_most_recently_closed_comes_back_first() {
    let mut opened = closed(&[1, 2, 3]);
    opened.select(&session(2));
    opened.close(&session(2), None);
    assert_eq!(
        opened.closed_len(),
        3,
        "a session closed twice is kept once"
    );
    for n in [2, 3, 1] {
        assert_eq!(opened.reopen(|_| true), Landing::Session(session(n)));
    }
    assert_eq!(opened.reopen(|_| true), Landing::Stay);
}

#[test]
fn the_closed_list_keeps_at_most_twenty() {
    let all: Vec<u64> = (1..=25).collect();
    let mut opened = closed(&all);
    assert_eq!(opened.closed_len(), 20);
    let mut last = Landing::Stay;
    while let found @ Landing::Session(_) = opened.reopen(|_| true) {
        last = found;
    }
    assert_eq!(
        last,
        Landing::Session(session(6)),
        "the oldest five fell off"
    );
}

#[test]
fn a_session_that_no_longer_exists_is_skipped() {
    let mut opened = closed(&[1, 2]);
    assert_eq!(
        opened.reopen(|id| id != &session(2)),
        Landing::Session(session(1))
    );
    assert!(!opened.can_reopen());
}

fn three_open() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Sessions(Ok(Listed {
        roots: vec![row(1, 10), row(2, 20), row(3, 30)],
        children: Vec::new(),
    })));
    for n in [1, 2, 3] {
        intents::frame(&mut app, FrameIntent::SelectSession(session(n)));
    }
    app.take_effects();
    app
}

#[test]
fn reopen_brings_back_the_last_tab_closed_and_shows_it() {
    let mut app = three_open();
    assert!(!app.can_reopen());
    intents::frame(&mut app, FrameIntent::CloseSession(session(2)));
    assert!(app.can_reopen());
    intents::frame(&mut app, FrameIntent::ReopenClosedSession);
    assert!(app.opened.contains(&session(2)));
    assert_eq!(app.current(), Some(&session(2)));
    assert!(!app.can_reopen());
    intents::frame(&mut app, FrameIntent::ReopenClosedSession);
    assert_eq!(app.opened.ids().len(), 3, "an empty list reopens nothing");
}

#[test]
fn close_others_feeds_the_stack_and_a_deleted_session_is_skipped() {
    let mut app = three_open();
    intents::frame(&mut app, FrameIntent::CloseOtherSessions(session(1)));
    assert_eq!(app.opened.ids(), [session(1)]);
    app.on(Event::Sessions(Ok(Listed {
        roots: vec![row(1, 10), row(2, 20)],
        children: Vec::new(),
    })));
    intents::frame(&mut app, FrameIntent::ReopenClosedSession);
    assert_eq!(
        app.current(),
        Some(&session(2)),
        "session 3 is gone, so 2 comes back"
    );
    assert_eq!(app.opened.ids(), [session(1), session(2)]);
}
