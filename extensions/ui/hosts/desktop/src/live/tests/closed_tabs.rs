//! Reopen closed tab: the stack gives the most recent first, keeps a tab
//! once, holds at most its cap and skips a session that no longer exists;
//! in the window, Close and Close others feed it and Reopen opens the last
//! one closed.

use systemprompt_ui_views::frame::FrameIntent;

use super::super::closed_tabs::{CAP, ClosedTabs};
use super::super::effect::Listed;
use super::super::{Event, LiveApp, intents};
use super::sessions::row;
use super::{session, signed_in};

fn all(_: &systemprompt_engine::store::SessionId) -> bool {
    true
}

#[test]
fn the_most_recently_closed_comes_back_first() {
    let mut closed = ClosedTabs::default();
    for n in [1, 2, 3, 2] {
        closed.push(session(n));
    }
    assert_eq!(closed.len(), 3, "a tab closed twice is kept once");
    assert_eq!(closed.pop(all), Some(session(2)));
    assert_eq!(closed.pop(all), Some(session(3)));
    assert_eq!(closed.pop(all), Some(session(1)));
    assert_eq!(closed.pop(all), None);
}

#[test]
fn the_stack_keeps_at_most_its_cap() {
    let mut closed = ClosedTabs::default();
    let total = u64::try_from(CAP).unwrap_or_else(|e| panic!("{e}")) + 5;
    for n in 1..=total {
        closed.push(session(n));
    }
    assert_eq!(closed.len(), CAP);
    let mut last = None;
    while let Some(id) = closed.pop(all) {
        last = Some(id);
    }
    assert_eq!(last, Some(session(6)), "the oldest five fell off");
}

#[test]
fn a_session_that_no_longer_exists_is_skipped() {
    let mut closed = ClosedTabs::default();
    closed.push(session(1));
    closed.push(session(2));
    assert_eq!(closed.pop(|id| id != &session(2)), Some(session(1)));
    assert!(closed.is_empty());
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
    assert!(!app.can_reopen_tab());
    intents::frame(&mut app, FrameIntent::CloseTab(session(2)));
    assert!(app.can_reopen_tab());
    intents::frame(&mut app, FrameIntent::ReopenClosedTab);
    assert!(app.tabs.contains(&session(2)));
    assert_eq!(app.current(), Some(&session(2)));
    assert!(!app.can_reopen_tab());
    intents::frame(&mut app, FrameIntent::ReopenClosedTab);
    assert_eq!(app.tabs.len(), 3, "an empty stack reopens nothing");
}

#[test]
fn close_others_feeds_the_stack_and_a_deleted_session_is_skipped() {
    let mut app = three_open();
    intents::frame(&mut app, FrameIntent::CloseOtherTabs(session(1)));
    assert_eq!(app.tabs, vec![session(1)]);
    app.on(Event::Sessions(Ok(Listed {
        roots: vec![row(1, 10), row(2, 20)],
        children: Vec::new(),
    })));
    intents::frame(&mut app, FrameIntent::ReopenClosedTab);
    assert_eq!(
        app.current(),
        Some(&session(2)),
        "session 3 is gone, so 2 comes back"
    );
    assert_eq!(app.tabs, vec![session(1), session(2)]);
}
