//! Two copies on one document, as the host tests stand in for the walk's
//! two windows: one moves its caret and the other shows that person in the
//! presence, with their caret and name flag over the paragraph; and a copy
//! joined to view sees an edit made in the other and cannot write.

use chrono::{Duration, Utc};
use systemprompt_drive::client::CollabLiveEvent;
use systemprompt_drive::collab::rich::LiveBlockKind;
use systemprompt_identifiers::UserId;
use systemprompt_models::documents::{
    AccessLevel, AwarenessCursor, AwarenessMode, AwarenessState, DocumentAwarenessEvent,
};
use systemprompt_ui_tour::capture;
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_views::components::editor::{BlockKind, EditCommand};

use super::super::drive::edit::{EditEffect, EditEvent, flush};
use super::super::drive::ui::workspace_document;
use super::super::{LiveApp, view};
use super::drive_edit::{Server, command, doc_id, edits, hear, opened, pump};
use super::drive_join::{DOC, browsing, open_document};

fn server() -> Server {
    Server::holding(&[
        (LiveBlockKind::Paragraph, "First words"),
        (LiveBlockKind::Paragraph, "Second words"),
    ])
}

// Why: the caret put in block `at`, and the place the copy posts for it,
// waking its throttle until it does.
fn caret_posted(app: &mut LiveApp, at: usize) -> AwarenessCursor {
    app.drive.ui.edit.editor.go_to(at);
    flush(app);
    for _ in 0..8 {
        for effect in edits(app) {
            match effect {
                EditEffect::Cursor { cursor, .. } => return cursor,
                EditEffect::Wake { at, probe, .. } => hear(
                    app,
                    EditEvent::Due {
                        id: doc_id(),
                        at,
                        probe,
                    },
                ),
                _ => {},
            }
        }
    }
    panic!("the caret was never posted");
}

// Why: the instance relays a person's place to every other copy under
// their own name.
fn relayed(to: &mut LiveApp, server: &Server, cursor: AwarenessCursor) {
    let said = DocumentAwarenessEvent {
        document_id: doc_id(),
        user_id: UserId::new("user-ana"),
        display_name: "Ana Ruiz".to_owned(),
        state: AwarenessState {
            session_id: Some(server.session.clone()),
            color: "blue".to_owned(),
            mode: AwarenessMode::Editing,
            cursor: Some(cursor),
            selection: Vec::new(),
            viewport: None,
            agent: None,
        },
        expires_at: Utc::now() + Duration::minutes(1),
    };
    hear(
        to,
        EditEvent::Live {
            id: doc_id(),
            event: Some(CollabLiveEvent::Awareness(Box::new(said))),
        },
    );
}

fn drawn(app: LiveApp) -> Vec<String> {
    let mut rt = capture::start(app, view::view, BRAND_SCHEME[0], (1200.0, 800.0));
    for _ in 0..120 {
        rt.frame(1.0 / 60.0);
    }
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| e.key)
        .collect()
}

#[test]
fn one_copys_caret_shows_in_the_other_with_its_name_flag_and_presence() {
    let mut server = server();
    let mut typing = opened(&mut server);
    let mut watching = opened(&mut server);
    let cursor = caret_posted(&mut typing, 1);
    relayed(&mut watching, &server, cursor);
    let doc = workspace_document(&watching, &doc_id(), "Plan.md");
    assert!(
        doc.presence.iter().any(|p| p.name == "Ana Ruiz"),
        "the other person is in the presence: {:?}",
        doc.presence
    );
    let keys = drawn(watching);
    for key in ["editor-peer-0-caret", "editor-peer-0-flag"] {
        assert!(keys.iter().any(|k| k == key), "{key} is drawn");
    }
}

#[test]
fn a_copy_joined_to_view_sees_the_others_edit_and_cannot_write() {
    let mut server = server();
    let mut typing = opened(&mut server);
    let mut viewing = browsing("markdown", "text/markdown");
    open_document(&mut viewing, DOC);
    flush(&mut viewing);
    let joined = server.join(AccessLevel::View);
    hear(
        &mut viewing,
        EditEvent::Joined {
            id: doc_id(),
            result: Ok(joined),
        },
    );
    edits(&mut viewing);
    assert!(viewing.drive.ui.edit.editor.is_read_only());
    command(
        &mut typing,
        &EditCommand::SetKind(BlockKind::Heading { level: 1 }),
    );
    let pushed = pump(&mut typing, &mut server, &mut [&mut viewing]);
    assert!(!pushed.is_empty(), "the edit left as a push");
    let seen = &viewing.drive.ui.edit.editor.doc().blocks()[0];
    assert_eq!(seen.kind, BlockKind::Heading { level: 1 });
    command(
        &mut viewing,
        &EditCommand::SetKind(BlockKind::Heading { level: 2 }),
    );
    let written = pump(&mut viewing, &mut server, &mut []);
    assert!(written.is_empty(), "a viewer's copy pushes nothing");
    assert_eq!(
        viewing.drive.ui.edit.editor.doc().blocks()[0].kind,
        BlockKind::Heading { level: 1 }
    );
}
