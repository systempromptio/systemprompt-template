//! The outline and the comment marks over the live editor: the outline is
//! the editor's headings as they stand, the current one follows the caret, a
//! heading pressed puts the caret at its block, a mark opens its thread in
//! the popup at its block and Escape puts it away, with the drawer on
//! Comments a mark selects its thread there instead, and a thread whose node
//! only the last read names sits beside the block that opens as its line did.

use systemprompt_drive::collab::rich::LiveBlockKind;
use systemprompt_harness::client::screen::drive::{AnchorChoice, PreviewText};
use systemprompt_models::documents::client::DriveComment;
use systemprompt_ui_views::components::drawer_tabs::DrawerTab;
use systemprompt_ui_views::drive::workspace::{CommentPopup, WorkspaceDocument, WorkspaceIntent};
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::drive::{DriveEvent, DriveProblem, PreviewRead};
use super::super::drive::actions::DriveAnswer;
use super::super::drive::ui::{part_keys, workspace_document, workspace_intent};
use super::super::{Event, LiveApp};
use super::drive_edit::{Server, doc_id, opened};

const THREAD: &str = "9f3e4d5c-6071-4c8d-8e9f-1a2b3c4d5e6f";

fn server() -> Server {
    Server::holding(&[
        (LiveBlockKind::Heading { level: 1 }, "Plan"),
        (LiveBlockKind::Paragraph, "First words"),
        (LiveBlockKind::Heading { level: 2 }, "Costs"),
        (LiveBlockKind::Paragraph, "Second words"),
    ])
}

fn document(app: &LiveApp) -> WorkspaceDocument {
    workspace_document(app, &doc_id(), "Plan.md")
}

fn node(server: &Server, at: usize) -> String {
    server.doc.read_document().blocks[at].id.as_str().to_owned()
}

// Why: one open thread anchored to the node of block `at`.
fn commented(app: &mut LiveApp, server: &Server, at: usize) {
    anchored(app, &node(server, at));
}

fn anchored(app: &mut LiveApp, node: &str) {
    let comment: DriveComment = serde_json::from_value(serde_json::json!({
        "id": THREAD,
        "anchor": { "node": node },
        "author_user_id": "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a",
        "author_name": "Ada", "body": "Check this",
        "created_at": "2026-01-01T00:00:00Z"
    }))
    .unwrap_or_else(|e| panic!("{e}"));
    app.on(Event::DriveAction(DriveAnswer::Comments {
        id: doc_id(),
        result: Ok(vec![comment]),
    }));
}

fn thread() -> RowRef {
    RowRef(THREAD.to_owned())
}

#[test]
fn the_outline_is_the_live_editors_headings_with_a_part_per_block() {
    let mut server = server();
    let app = opened(&mut server);
    let doc = document(&app);
    let headings: Vec<(&str, usize, u8)> = doc
        .outline
        .iter()
        .map(|h| (h.text.as_str(), h.paragraph, h.level))
        .collect();
    assert_eq!(headings, [("Plan", 0, 1), ("Costs", 2, 2)]);
    assert_eq!(doc.blocks.len(), 4, "a part per block: {:?}", doc.blocks);
    assert!(
        doc.focus.is_some(),
        "an editor names the field a press focuses"
    );
    let keys = part_keys(&app);
    for key in ["outline-item-0", "outline-item-1"] {
        assert!(keys.iter().any(|k| k == key), "{key} is reported: {keys:?}");
    }
}

#[test]
fn the_current_heading_follows_the_caret() {
    let mut server = server();
    let mut app = opened(&mut server);
    app.drive.ui.edit.editor.go_to(1);
    assert_eq!(document(&app).reading, Some(0));
    app.drive.ui.edit.editor.go_to(3);
    assert_eq!(document(&app).reading, Some(1));
    app.drive.ui.edit.editor.go_to(2);
    assert_eq!(document(&app).reading, Some(1), "on the heading itself");
}

#[test]
fn a_heading_pressed_puts_the_caret_at_its_block() {
    let mut server = server();
    let mut app = opened(&mut server);
    let costs = document(&app).outline[1].id.clone();
    workspace_intent(&mut app, WorkspaceIntent::GoToHeading(costs));
    let caret = app.drive.ui.edit.editor.doc().caret();
    assert_eq!((caret.block, caret.offset), (2, 0));
    assert_eq!(document(&app).reading, Some(1));
}

#[test]
fn a_mark_opens_its_thread_in_the_popup_at_its_block_and_closing_clears_it() {
    let mut server = server();
    let mut app = opened(&mut server);
    commented(&mut app, &server, 3);
    app.drive.ui.workspace.drawer.select(DrawerTab::Info);
    let doc = document(&app);
    assert_eq!(doc.threads.list().len(), 1);
    assert_eq!(doc.threads.list()[0].paragraph(), Some(3));
    let keys = part_keys(&app);
    assert!(keys.iter().any(|k| k == "comment-mark-3"), "{keys:?}");
    workspace_intent(&mut app, WorkspaceIntent::OpenThread(thread()));
    let doc = document(&app);
    assert_eq!(
        doc.popup,
        Some(CommentPopup {
            paragraph: 3,
            thread: Some(thread())
        })
    );
    assert_eq!(doc.selected, Some(thread()));
    workspace_intent(&mut app, WorkspaceIntent::ClosePopup);
    let doc = document(&app);
    assert_eq!(doc.popup, None);
    assert_eq!(app.drive.ui.workspace.comment_on, None);
    assert_eq!(doc.selected, Some(thread()), "the mark stays current");
}

#[test]
fn with_the_drawer_on_comments_a_mark_selects_its_thread_there() {
    let mut server = server();
    let mut app = opened(&mut server);
    commented(&mut app, &server, 1);
    workspace_intent(&mut app, WorkspaceIntent::OpenTab(DrawerTab::Comments));
    workspace_intent(&mut app, WorkspaceIntent::OpenThread(thread()));
    let doc = document(&app);
    assert_eq!(doc.selected, Some(thread()));
    assert_eq!(doc.popup, None, "no second surface over the drawer");
}

#[test]
fn a_thread_on_a_node_no_block_holds_is_gone_while_editing() {
    let mut server = server();
    let mut app = opened(&mut server);
    anchored(&mut app, "no-such-node");
    let doc = document(&app);
    assert_eq!(doc.threads.list().len(), 1);
    assert_eq!(doc.threads.list()[0].paragraph(), None);
    let keys = part_keys(&app);
    assert!(
        !keys.iter().any(|k| k.starts_with("comment-mark-")),
        "no block carries its mark: {keys:?}"
    );
}

// Why: the last read's lines as the instance names them, which are not the
// nodes the joined replica gives the same blocks.
fn read(app: &mut LiveApp, lines: &[(&str, &str)]) {
    let anchors = lines
        .iter()
        .map(|(node, excerpt)| AnchorChoice {
            node: (*node).to_owned(),
            excerpt: (*excerpt).to_owned(),
        })
        .collect();
    app.on(Event::Drive(DriveEvent::Preview {
        id: doc_id(),
        read: Box::new(PreviewRead {
            detail: Err(DriveProblem::Withheld),
            text: Ok(PreviewText {
                markdown: "# Plan\n\nFirst words\n\n## Costs\n\nSecond words".to_owned(),
                anchors,
                truncated: false,
            }),
            revisions: Ok(Vec::new()),
            threads: Ok(Vec::new()),
        }),
    }));
}

#[test]
fn a_thread_on_a_node_only_the_read_names_sits_beside_the_block_with_its_words() {
    let mut server = server();
    let mut app = opened(&mut server);
    read(
        &mut app,
        &[
            ("read.2", "Plan"),
            ("read.4", "First words"),
            ("read.6", "Costs"),
            ("read.8", "Second words"),
        ],
    );
    anchored(&mut app, "read.8");
    let doc = document(&app);
    assert_eq!(doc.threads.list().len(), 1);
    assert_eq!(
        doc.threads.list()[0].paragraph(),
        Some(3),
        "the thread sits beside the block that opens as the read's line did"
    );
    let keys = part_keys(&app);
    assert!(
        keys.iter().any(|k| k.starts_with("comment-mark-")),
        "its block carries the mark: {keys:?}"
    );
}

#[test]
fn the_outline_chord_opens_the_flyout_where_the_rail_has_no_room() {
    let mut server = server();
    let mut app = opened(&mut server);
    app.window.frame.width = 480.0;
    app.work.side.width = 0.0;
    workspace_intent(&mut app, WorkspaceIntent::ToggleOutline);
    assert!(
        app.drive.ui.workspace.panes.over,
        "the chord opens the outline over the page"
    );
    workspace_intent(&mut app, WorkspaceIntent::ToggleOutline);
    assert!(!app.drive.ui.workspace.panes.over, "and puts it away again");
}

#[test]
fn the_popup_closes_when_its_thread_is_no_longer_listed() {
    let mut server = server();
    let mut app = opened(&mut server);
    commented(&mut app, &server, 3);
    app.drive.ui.workspace.drawer.select(DrawerTab::Info);
    workspace_intent(&mut app, WorkspaceIntent::OpenThread(thread()));
    assert!(document(&app).popup.is_some());
    app.on(Event::DriveAction(DriveAnswer::Comments {
        id: doc_id(),
        result: Ok(Vec::new()),
    }));
    assert_eq!(
        document(&app).popup,
        None,
        "it does not turn into a new comment there"
    );
}

#[test]
fn a_new_comment_keeps_the_node_it_was_opened_on() {
    let mut server = server();
    let mut app = opened(&mut server);
    workspace_intent(&mut app, WorkspaceIntent::CommentOn(RowRef("3".to_owned())));
    assert_eq!(
        app.drive.ui.workspace.comment_node.as_deref(),
        Some(node(&server, 3).as_str())
    );
    app.drive.ui.edit.editor.go_to(0);
    app.drive.ui.workspace.note.text = "Look here".to_owned();
    workspace_intent(&mut app, WorkspaceIntent::SendComment);
    assert_eq!(app.drive.ui.workspace.comment_node, None);
    assert_eq!(app.drive.ui.workspace.comment_on, None);
}
