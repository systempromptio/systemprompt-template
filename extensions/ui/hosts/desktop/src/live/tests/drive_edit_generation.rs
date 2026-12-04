//! A document left and joined again takes only its own session's answers:
//! a late join, push or timer answer from the session before it is dropped,
//! and the new session's own join is taken.

use systemprompt_drive::collab::rich::LiveBlockKind;
use systemprompt_identifiers::DocumentEditSessionId;
use systemprompt_models::documents::AccessLevel;
use systemprompt_ui_views::editor::collab::{CollabLink, CollabSession};

use super::super::LiveApp;
use super::super::drive::edit::{EditEffect, EditEvent, LiveEdit, PushFailure, flush};
use super::drive_edit::{Server, doc_id, edits, hear};
use super::drive_join::{DOC, browsing, open_document};

fn join_of(asked: &[EditEffect]) -> u64 {
    asked
        .iter()
        .find_map(|e| match e {
            EditEffect::Join { generation, .. } => Some(*generation),
            _ => None,
        })
        .unwrap_or_else(|| panic!("a join: {asked:?}"))
}

fn session(app: &LiveApp) -> Option<DocumentEditSessionId> {
    app.drive
        .ui
        .edit
        .session()
        .and_then(CollabSession::session)
        .cloned()
}

#[test]
fn a_late_answer_to_the_session_before_a_rejoin_is_dropped() {
    let mut server = Server::holding(&[(LiveBlockKind::Paragraph, "hello")]);
    let mut app = browsing("markdown", "text/markdown");
    open_document(&mut app, DOC);
    flush(&mut app);
    let first = join_of(&edits(&mut app));
    app.drive.open = None;
    flush(&mut app);
    let _left = edits(&mut app);
    open_document(&mut app, DOC);
    flush(&mut app);
    let second = join_of(&edits(&mut app));
    assert_ne!(first, second, "the rejoin is a session of its own");
    let late = server.join(AccessLevel::Edit);
    hear(
        &mut app,
        EditEvent::Joined {
            id: doc_id(),
            generation: first,
            result: Ok(late),
        },
    );
    assert_eq!(session(&app), None, "the first session's join is not taken");
    assert!(
        edits(&mut app)
            .iter()
            .all(|e| !matches!(e, EditEffect::OpenLive(_)))
    );
    hear(
        &mut app,
        EditEvent::Pushed {
            id: doc_id(),
            generation: first,
            result: Err(PushFailure::Unreachable),
        },
    );
    assert_ne!(
        app.drive.ui.edit.session().map(CollabSession::link),
        Some(CollabLink::Offline),
        "the first session's push does not take this one offline"
    );
    assert!(
        edits(&mut app)
            .iter()
            .all(|e| !matches!(e, EditEffect::Wake { probe: true, .. }))
    );
    let far = u64::MAX / 2;
    hear(
        &mut app,
        EditEvent::Due {
            id: doc_id(),
            at: far,
            probe: false,
            generation: first,
        },
    );
    let clock = app.drive.ui.edit.live.as_ref().map(LiveEdit::clock);
    assert!(
        clock.is_some_and(|c| c < far),
        "the first session's timer moves nothing"
    );
    let own = server.join(AccessLevel::Edit);
    hear(
        &mut app,
        EditEvent::Joined {
            id: doc_id(),
            generation: second,
            result: Ok(own),
        },
    );
    assert_eq!(session(&app), Some(server.session.clone()));
    assert!(
        edits(&mut app)
            .iter()
            .any(|e| matches!(e, EditEffect::OpenLive(_)))
    );
}
