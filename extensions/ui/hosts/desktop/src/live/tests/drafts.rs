//! Per-session drafts: switching sessions keeps each one's text with it,
//! the new session keeps its own, a relaunch finds them where they were
//! left, a deleted session's draft goes with it, and the file reads back
//! whole or opens empty.

use std::path::PathBuf;

use systemprompt_device::view::AccountStatus;
use systemprompt_engine::store::Change;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::FrameIntent;

use super::super::drafts::MAX_DRAFTS;
use super::super::paths::LivePaths;
use super::super::{Drafts, Event, LiveApp, Start, intents};
use super::{account, session, signed_in};

fn typed(app: &mut LiveApp, text: &str) {
    app.composer.draft = TextEdit::new(text);
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("harness-drafts-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    dir
}

#[test]
fn each_session_keeps_its_own_draft_across_a_switch() {
    let mut app = signed_in();
    typed(&mut app, "for the new session");
    intents::frame(&mut app, FrameIntent::SelectSession(session(1)));
    assert!(app.composer.draft.text.is_empty());
    typed(&mut app, "for one");
    intents::frame(&mut app, FrameIntent::SelectSession(session(2)));
    assert!(app.composer.draft.text.is_empty());
    intents::frame(&mut app, FrameIntent::SelectSession(session(1)));
    assert_eq!(app.composer.draft.text, "for one");
    intents::frame(&mut app, FrameIntent::NewSession);
    assert_eq!(app.composer.draft.text, "for the new session");
}

#[test]
fn an_emptied_draft_leaves_no_entry() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::SelectSession(session(1)));
    typed(&mut app, "   ");
    intents::frame(&mut app, FrameIntent::NewSession);
    assert!(app.drafts.sessions.is_empty());
}

#[test]
fn a_relaunch_finds_each_draft_where_it_was_left() {
    let mut app = signed_in();
    typed(&mut app, "home text");
    intents::frame(&mut app, FrameIntent::SelectSession(session(3)));
    typed(&mut app, "session text");
    let saved = app.drafts_to_save();
    assert_eq!(saved.get(None), "home text");
    assert_eq!(saved.get(Some(&session(3))), "session text");
    let mut again = LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        project: Some("/work/acme".into()),
        drafts: saved,
        ..Start::default()
    });
    assert_eq!(again.composer.draft.text, "home text");
    intents::frame(&mut again, FrameIntent::SelectSession(session(3)));
    assert_eq!(again.composer.draft.text, "session text");
}

#[test]
fn a_deleted_session_takes_its_draft_with_it() {
    let mut app = signed_in();
    app.drafts.set(Some(&session(4)), "never sent");
    app.on(Event::Changes(vec![Change::SessionDeleted {
        id: session(4),
        project_id: super::sessions::row(4, 0).project_id,
        parent_id: None,
    }]));
    assert_eq!(app.drafts.get(Some(&session(4))), "");
}

#[test]
fn past_the_cap_the_oldest_sessions_drafts_are_dropped() {
    let mut drafts = Drafts::default();
    let mut last = 0;
    for n in (1_u64..).take(MAX_DRAFTS + 1) {
        drafts.set(Some(&session(n)), "text");
        last = n;
    }
    assert_eq!(drafts.sessions.len(), MAX_DRAFTS);
    assert_eq!(drafts.get(Some(&session(1))), "");
    assert_eq!(drafts.get(Some(&session(last))), "text");
}

#[test]
fn the_drafts_file_reads_back_whole_or_opens_empty() {
    let dir = scratch("round-trip");
    let path = dir.join("desktop-drafts.json");
    assert_eq!(Drafts::load(&path), Drafts::default());
    let mut drafts = Drafts::default();
    drafts.set(None, "home");
    drafts.set(Some(&session(5)), "five");
    drafts.save(&path).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(Drafts::load(&path), drafts);
    std::fs::write(&path, b"{ not json").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(Drafts::load(&path), Drafts::default());
}

#[test]
fn the_drafts_file_sits_in_state_beside_the_window() {
    let paths = LivePaths::under(PathBuf::from("/data/harness"), PathBuf::from("/home/me"));
    assert_eq!(
        paths.drafts_file(),
        PathBuf::from("/data/harness/state/desktop-drafts.json")
    );
}
