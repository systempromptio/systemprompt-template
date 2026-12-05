//! A session's edits: its changed files read when the store's summary moves
//! and each opening its diff with Back, Revert to here confirmed before it
//! goes to the engine, the reverted strip's Restore, the revert link asking
//! the same confirmation, and Rename through its dialog.

use std::path::PathBuf;

use systemprompt_engine::run::RunStatus;
use systemprompt_engine::store::{Change, IdClock};
use systemprompt_engine::workspace::{FileDiff, FileStatus};
use systemprompt_models::session::{
    DiffSummary, Message, MessageWithParts, Part, PartBody, RevertMarker, Session, UserMessage,
};
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::work::WorkSubject;
use systemprompt_ui_views::frame::{DiffRow, FrameIntent, SessionMenuAction};
use systemprompt_ui_views::transcript::{RowRef, TranscriptIntent};

use super::super::edits::{EditKind, EditsEffect, EditsEvent};
use super::super::effect::{Listed, Loaded};
use super::super::links::apply;
use super::super::{Effect, Event, LiveApp, edits, intents};
use super::sessions::row;
use super::{failed, session, signed_in};
use crate::headless::deeplink::Link;

const PATCH: &str = "diff --git a/src/lib.rs b/src/lib.rs\n--- a/src/lib.rs\n+++ b/src/lib.rs\n@@ -1,3 +1,3 @@\n fn main() {\n-    old();\n+    new();\n }\n";

fn changed() -> FileDiff {
    FileDiff {
        path: PathBuf::from("src/lib.rs"),
        status: FileStatus::Modified,
        additions: 1,
        deletions: 1,
        binary: false,
        patch: PATCH.to_owned(),
    }
}

fn prompt(clock: &IdClock, text: &str) -> MessageWithParts {
    let user = UserMessage::new(clock, session(2), "build", "claude-sonnet");
    let body = PartBody::Text {
        text: text.to_owned(),
        synthetic: false,
    };
    let parts = vec![Part::new(clock, session(2), user.id.clone(), body)];
    MessageWithParts {
        message: Message::User(user),
        parts,
    }
}

fn open_with(session_row: Session, messages: Vec<MessageWithParts>) -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Sessions(Ok(Listed {
        roots: vec![session_row.clone()],
        children: Vec::new(),
    })));
    intents::frame(&mut app, FrameIntent::SelectSession(session_row.id.clone()));
    let loaded = Loaded {
        session: Some(session_row),
        messages,
        permissions: Vec::new(),
        questions: Vec::new(),
        status: RunStatus::Idle,
    };
    app.on(Event::Loaded {
        id: session(2),
        result: Ok(loaded),
    });
    app
}

fn edits_of(effects: &[Effect]) -> Vec<&EditsEffect> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::Edits(edit) => Some(edit),
            _ => None,
        })
        .collect()
}

#[test]
fn the_changed_files_are_read_once_per_summary_and_open_their_diff() {
    let mut app = open_with(row(2, 10), Vec::new());
    let effects = app.take_effects();
    assert!(matches!(&edits_of(&effects)[..], [EditsEffect::ReadChanges(id)] if *id == session(2)));
    assert!(
        app.changed_files().is_none(),
        "nothing is listed before the read lands"
    );
    app.on(Event::Edits(EditsEvent::Changes {
        id: session(2),
        result: Ok(vec![changed()]),
    }));
    let files = app.changed_files().unwrap_or_default();
    assert_eq!(files.len(), 1);
    assert_eq!(
        (files[0].path.as_str(), files[0].added, files[0].removed),
        ("src/lib.rs", 1, 1)
    );
    let mut moved = row(2, 11);
    moved.summary = DiffSummary {
        additions: 2,
        deletions: 1,
        files: 1,
    };
    app.on(Event::Changes(vec![Change::SessionUpdated(Box::new(
        moved,
    ))]));
    assert_eq!(
        edits_of(&app.take_effects()).len(),
        1,
        "a moved summary reads the files again"
    );
    intents::frame(&mut app, FrameIntent::OpenChange("src/lib.rs".to_owned()));
    assert!(
        matches!(app.work.pane.current(), Some(WorkSubject::Change { path, .. }) if path == "src/lib.rs")
    );
    assert!(app.work.side.open, "the diff opens in the working pane");
    let page = app.diff_page().cloned().unwrap_or_default();
    assert_eq!((page.added, page.removed), (1, 1));
    assert!(matches!(page.rows.first(), Some(DiffRow::Hunk(_))));
    assert!(
        page.rows
            .iter()
            .any(|r| matches!(r, DiffRow::Line(l) if l.text.contains("new()")))
    );
    intents::frame(&mut app, FrameIntent::CloseChange);
    assert!(app.diff_page().is_none());
    assert!(
        app.work.pane.is_empty(),
        "Back from the only subject closes the pane"
    );
}

#[test]
fn revert_to_here_waits_for_confirmation_and_goes_to_the_engine() {
    let clock = IdClock::new();
    let first = prompt(&clock, "Build it");
    let id = first.message.id().as_str().to_owned();
    let mut app = open_with(row(2, 10), vec![first]);
    app.take_effects();
    intents::transcript(&mut app, TranscriptIntent::RevertTo(RowRef(id.clone())));
    assert!(app.edits.confirm_revert.is_some());
    assert!(
        app.take_effects().is_empty(),
        "nothing is undone before the confirmation"
    );
    intents::frame(&mut app, FrameIntent::CancelRevert);
    assert!(app.edits.confirm_revert.is_none());
    intents::transcript(&mut app, TranscriptIntent::RevertTo(RowRef(id.clone())));
    intents::frame(&mut app, FrameIntent::ConfirmRevert);
    let effects = app.take_effects();
    assert!(
        matches!(&edits_of(&effects)[..], [EditsEffect::Revert { message, .. }] if message.as_str() == id)
    );
    if let Some(open) = app.open.as_mut() {
        open.status = RunStatus::Busy;
    }
    intents::transcript(&mut app, TranscriptIntent::RevertTo(RowRef(id)));
    assert!(
        app.edits.confirm_revert.is_none(),
        "a running session is not reverted"
    );
}

#[test]
fn a_reverted_session_offers_restore_until_the_engine_clears_it() {
    let clock = IdClock::new();
    let first = prompt(&clock, "Build it");
    let mut reverted = row(2, 10);
    reverted.revert = Some(RevertMarker {
        message_id: first.message.id().clone(),
        part_id: None,
        snapshot: None,
        diff: None,
    });
    let mut app = open_with(reverted, vec![first]);
    app.take_effects();
    assert!(app.is_reverted());
    intents::frame(&mut app, FrameIntent::Unrevert);
    let effects = app.take_effects();
    assert!(matches!(&edits_of(&effects)[..], [EditsEffect::Unrevert(id)] if *id == session(2)));
    app.on(Event::Changes(vec![Change::SessionUpdated(Box::new(row(
        2, 12,
    )))]));
    assert!(
        !app.is_reverted(),
        "the strip goes once the store holds no revert"
    );
}

#[test]
fn a_revert_link_opens_the_session_and_asks_about_its_prompt() {
    let clock = IdClock::new();
    let (first, second) = (prompt(&clock, "one"), prompt(&clock, "two"));
    let want = first.message.id().clone();
    let mut app = signed_in();
    let link = Link::ConfirmRevert {
        session: session(2),
        prompt: std::num::NonZeroUsize::new(1),
    };
    apply(&mut app, link, false);
    assert_eq!(app.current(), Some(&session(2)));
    assert!(
        app.edits.confirm_revert.is_none(),
        "it waits for the session's read"
    );
    let loaded = Loaded {
        session: Some(row(2, 10)),
        messages: vec![first, second],
        permissions: Vec::new(),
        questions: Vec::new(),
        status: RunStatus::Idle,
    };
    app.on(Event::Loaded {
        id: session(2),
        result: Ok(loaded),
    });
    assert_eq!(
        app.edits.confirm_revert.as_ref().map(|(_, m)| m),
        Some(&want)
    );
}

#[test]
fn rename_saves_a_new_name_and_keeps_an_empty_one_open() {
    let mut app = open_with(row(2, 10), Vec::new());
    app.take_effects();
    intents::frame(
        &mut app,
        FrameIntent::SessionAction(session(2), SessionMenuAction::Rename),
    );
    assert_eq!(app.edits.renaming, Some(session(2)));
    assert_eq!(app.edits.name.text, "Session 2");
    intents::frame(&mut app, FrameIntent::ConfirmRename);
    assert!(
        app.take_effects().is_empty(),
        "an unchanged name sends nothing"
    );
    intents::frame(
        &mut app,
        FrameIntent::SessionAction(session(2), SessionMenuAction::Rename),
    );
    app.edits.name = TextEdit::new("   ");
    intents::frame(&mut app, FrameIntent::ConfirmRename);
    assert!(
        app.edits.renaming.is_some(),
        "an empty name keeps the dialog open"
    );
    app.edits.name = TextEdit::new("  Release notes ");
    intents::frame(&mut app, FrameIntent::ConfirmRename);
    let effects = app.take_effects();
    assert!(
        matches!(&edits_of(&effects)[..], [EditsEffect::Rename { title, .. }] if title == "Release notes")
    );
    intents::frame(
        &mut app,
        FrameIntent::SessionAction(session(2), SessionMenuAction::Rename),
    );
    intents::frame(&mut app, FrameIntent::CancelRename);
    assert!(app.edits.renaming.is_none());
}

#[test]
fn a_failed_edit_on_the_open_session_is_named_in_the_composer() {
    let mut app = open_with(row(2, 10), Vec::new());
    let failed = EditsEvent::Done {
        id: session(2),
        kind: EditKind::Revert,
        result: Err(failed("the run is busy")),
    };
    app.on(Event::Edits(failed));
    assert!(
        matches!(&app.composer.phase, systemprompt_ui_views::composer::SendPhase::Failed { cause } if cause.contains("busy"))
    );
}

#[test]
fn the_dialogs_are_drawn_only_while_they_wait() {
    let clock = IdClock::new();
    let first = prompt(&clock, "Build it");
    let id = first.message.id().as_str().to_owned();
    let mut app = open_with(row(2, 10), vec![first]);
    let t = current().tokens(false);
    let mut layer = Vec::new();
    edits::view::dialogs(&app, t, &mut layer);
    assert_eq!(layer.len(), 0);
    intents::transcript(&mut app, TranscriptIntent::RevertTo(RowRef(id)));
    edits::view::dialogs(&app, t, &mut layer);
    let revert_only = layer.len();
    assert!(revert_only > 0);
    layer.clear();
    intents::frame(
        &mut app,
        FrameIntent::SessionAction(session(2), SessionMenuAction::Rename),
    );
    edits::view::dialogs(&app, t, &mut layer);
    assert!(
        layer.len() > revert_only,
        "the rename dialog joins the revert's"
    );
}
