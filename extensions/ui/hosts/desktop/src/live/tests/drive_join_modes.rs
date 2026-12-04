//! Every reader of a text document joins its live session in the mode
//! their access gives: a viewer in view mode, where typing changes nothing;
//! a commenter in comment mode, who still comments; the bar says the join
//! is under way over the last read body until the editor replaces it; one
//! Read or Edit switch is drawn for a text document, and none over a sheet
//! or a deck its reader may edit, which has no read mode of its own.

use systemprompt_drive::client::{CollabJoinMode, CollabJoined};
use systemprompt_identifiers::DocumentEditSessionId;
use systemprompt_models::documents::AccessLevel;
use systemprompt_ui_tour::capture;
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_views::components::editor::{EditBlock, EditorLens, editor_view_with};
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::drive::workspace::WorkspaceIntent;
use systemprompt_ui_views::editor::{JOINING_KEY, SAVE_KEY};
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::transcript::RowRef;

use super::super::drive::actions::DriveRequest;
use super::super::drive::edit::{EditEffect, EditEvent, on_event};
use super::super::drive::ui::workspace_intent;
use super::super::{Effect, LiveApp, Page, view};
use super::drive_desks::{
    DECK_MIME, SHEET_MIME, Server, browsing_as, doc_id, edits, opened, settle,
};
use super::drive_edit::generation_of;
use super::drive_join::{DOC, open_document};

const SESSION: &str = "6d7e8f9a-0b1c-4d2e-8f3a-4b5c6d7e8f9a";
const WINDOW: (f32, f32) = (1400.0, 900.0);
const MODE: &str = "workspace-mode-group";

fn joined(level: AccessLevel) -> Box<CollabJoined> {
    let server = Server::text();
    Box::new(CollabJoined {
        protocol: 1,
        session_id: DocumentEditSessionId::new(SESSION),
        snapshot: server
            .doc
            .snapshot()
            .unwrap_or_else(|e| panic!("snapshot: {e}")),
        version: server.doc.version(),
        seq: 0,
        head_revision: None,
        engine: "loro".to_owned(),
        wire_version: "1".to_owned(),
        model: "rich".to_owned(),
        model_version: 1,
        level,
        peer_id: 40,
    })
}

fn open_as(access: &str) -> (LiveApp, Vec<EditEffect>) {
    let mut app = browsing_as("markdown", "text/markdown", access);
    open_document(&mut app, DOC);
    settle(&mut app);
    let asked = edits(&mut app);
    (app, asked)
}

fn join_mode(asked: &[EditEffect]) -> Option<CollabJoinMode> {
    asked.iter().find_map(|e| match e {
        EditEffect::Join { mode, .. } => Some(*mode),
        _ => None,
    })
}

fn answer(app: &mut LiveApp, level: AccessLevel) {
    let generation = generation_of(app);
    on_event(
        app,
        EditEvent::Joined {
            id: doc_id(),
            generation,
            result: Ok(joined(level)),
        },
    );
    settle(app);
}

fn texts(app: &LiveApp) -> Vec<String> {
    let doc = app.drive.ui.edit.editor.doc();
    doc.blocks().iter().map(EditBlock::plain).collect()
}

const LENS: EditorLens<LiveApp> = EditorLens {
    read: |app| &app.drive.ui.edit.editor,
    write: |app| &mut app.drive.ui.edit.editor,
};

fn body(app: &LiveApp, cx: &mut Cx<LiveApp>) -> El {
    let t = current().tokens(app.dark(cx.system_dark()));
    editor_view_with(t, &app.drive.ui.edit.editor, LENS)
}

fn drawn(mut app: LiveApp) -> Vec<String> {
    app.page = Page::Section(DestinationView::Drive);
    let mut rt = capture::start(app, view::view, BRAND_SCHEME[0], WINDOW);
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| e.key)
        .collect()
}

fn count(keys: &[String], key: &str) -> usize {
    keys.iter().filter(|k| k.as_str() == key).count()
}

#[test]
fn a_viewer_joins_in_view_mode_and_typing_changes_nothing() {
    let (mut app, asked) = open_as("viewer");
    assert_eq!(join_mode(&asked), Some(CollabJoinMode::View), "{asked:?}");
    answer(&mut app, AccessLevel::View);
    assert!(app.drive.ui.edit.live.is_some());
    assert!(app.drive.ui.edit.editor.is_read_only());
    assert_eq!(texts(&app), ["hello"]);
    let mut rt = Runtime::new(app, body, (900.0, 700.0), Env::new(false, 2.0));
    rt.check_live_only(false);
    rt.frame(0.0);
    rt.update(|_, tx| tx.focus("drive-doc-field", false));
    for c in ["O", "K"] {
        rt.key(KeyEvent {
            key: Key::Text(c.to_owned()),
            mods: Mods::default(),
        });
        rt.frame(1.0 / 60.0);
    }
    let mut pushed = true;
    rt.update(|app, _| {
        settle(app);
        pushed = edits(app)
            .iter()
            .any(|e| matches!(e, EditEffect::Push { .. }));
    });
    assert!(!pushed, "a viewer's keys send nothing");
    assert_eq!(texts(&rt.state), ["hello"]);
}

#[test]
fn a_commenter_joins_in_comment_mode_and_still_comments() {
    let (mut app, asked) = open_as("commenter");
    assert_eq!(
        join_mode(&asked),
        Some(CollabJoinMode::Comment),
        "{asked:?}"
    );
    answer(&mut app, AccessLevel::Comment);
    assert!(app.drive.ui.edit.editor.is_read_only());
    workspace_intent(&mut app, WorkspaceIntent::CommentOn(RowRef("0".to_owned())));
    app.drive.ui.workspace.note.text = "Look here".to_owned();
    workspace_intent(&mut app, WorkspaceIntent::SendComment);
    let sent = app.take_effects().into_iter().any(|e| {
        matches!(e, Effect::DriveAction(DriveRequest::Comment { body, .. }) if body == "Look here")
    });
    assert!(sent, "the comment is sent");
}

#[test]
fn the_joining_state_is_drawn_then_replaced_by_the_editor() {
    let (app, asked) = open_as("owner");
    assert_eq!(join_mode(&asked), Some(CollabJoinMode::Edit));
    let joining = drawn(app);
    assert_eq!(count(&joining, JOINING_KEY), 1, "{joining:?}");
    assert_eq!(count(&joining, "workspace-reading"), 1);
    assert_eq!(count(&joining, MODE), 1);
    let (mut app, _) = open_as("owner");
    answer(&mut app, AccessLevel::Edit);
    let live = drawn(app);
    assert_eq!(count(&live, JOINING_KEY), 0);
    assert_eq!(count(&live, SAVE_KEY), 1);
    assert_eq!(count(&live, "workspace-reading"), 0);
}

#[test]
fn one_mode_switch_is_drawn_for_a_text_document_and_none_over_an_editable_desk() {
    for (access, level) in [("owner", AccessLevel::Edit), ("viewer", AccessLevel::View)] {
        let (mut app, _) = open_as(access);
        answer(&mut app, level);
        let keys = drawn(app);
        assert_eq!(count(&keys, MODE), 1, "{access}: {keys:?}");
        assert_eq!(count(&keys, "workspace-mode-read"), 0);
        assert_eq!(count(&keys, "workspace-mode-row"), 0);
    }
    for (format, mime, mut server) in [
        ("xlsx", SHEET_MIME, Server::sheet()),
        ("pptx", DECK_MIME, Server::deck()),
    ] {
        let keys = drawn(opened(format, mime, &mut server));
        assert_eq!(count(&keys, MODE), 0, "{format}: {keys:?}");
    }
}
