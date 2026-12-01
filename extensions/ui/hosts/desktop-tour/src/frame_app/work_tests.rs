//! The working pane's reducer and the three columns, checked without
//! drawing: each side and pane intent moves the state the way the live host
//! does, the fit floats or docks the pane by the window's width, and the
//! open sessions follow selection, close and the tab chords.

use systemprompt_harness::client::screen::frame::MainArea;
use systemprompt_ui_views::drive::DriveIntent;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::{PANE_MAX, SIDEBAR_MIN, Shown, WorkIntent, WorkSubject};

use super::seed::{self, session_id};
use super::work::apply_drive;
use super::work_view::fitted;
use super::{FrameApp, apply, fixtures, seed_work};

fn work(app: &mut FrameApp, intent: WorkIntent) {
    apply(app, FrameIntent::Work(intent));
}

#[test]
fn the_pane_toggles_and_resizes_within_its_range() {
    let mut app = seed::opened();
    work(&mut app, WorkIntent::TogglePane);
    assert!(app.work.side.open && app.work.pane.is_empty());
    work(&mut app, WorkIntent::ResizePane(10_000.0));
    assert!(app.work.side.width <= PANE_MAX);
    work(&mut app, WorkIntent::ResizeSidebar(0.0));
    assert!((app.work.sidebar.width - SIDEBAR_MIN).abs() < f32::EPSILON);
    work(&mut app, WorkIntent::TogglePane);
    assert!(!app.work.side.open);
}

#[test]
fn a_document_binds_until_cleared_and_close_empties_the_pane() {
    let mut app = seed_work::document();
    assert_eq!(app.work.cards(fixtures::DOCUMENT).len(), 2);
    assert!(app.work.pane.bound().is_some() && !app.work.cleared);
    work(&mut app, WorkIntent::ClearBinding);
    assert!(app.work.cleared);
    work(&mut app, WorkIntent::AskAbout);
    assert!(!app.work.cleared);
    work(&mut app, WorkIntent::Close);
    assert!(app.work.pane.is_empty() && !app.work.side.open);
}

#[test]
fn an_answered_proposal_leaves_the_review_and_accept_all_clears_it() {
    let mut app = seed_work::document();
    let first = app.work.cards(fixtures::DOCUMENT)[0].id.clone();
    work(&mut app, WorkIntent::AcceptProposal(first));
    assert_eq!(app.work.cards(fixtures::DOCUMENT).len(), 1);
    let document = fixtures::DOCUMENT.to_owned();
    work(&mut app, WorkIntent::AcceptAllProposals { document });
    assert!(app.work.cards(fixtures::DOCUMENT).is_empty());
    assert!(app.work.pane.bound().is_some(), "the document stays bound");
}

#[test]
fn back_and_forward_walk_the_pane_history() {
    let mut app = seed_work::three_columns();
    let artifact = WorkSubject::Artifact {
        id: fixtures::TABLE.to_owned(),
        title: "Revenue by region".to_owned(),
    };
    work(&mut app, WorkIntent::Open(artifact.clone()));
    work(&mut app, WorkIntent::Back);
    assert!(matches!(
        app.work.pane.current(),
        Some(WorkSubject::Destination(_))
    ));
    work(&mut app, WorkIntent::Forward);
    assert_eq!(app.work.pane.current(), Some(&artifact));
}

#[test]
fn the_pane_floats_where_it_cannot_dock_and_docks_where_it_can() {
    let app = seed_work::document();
    assert!(matches!(fitted(&app, 800.0, true).pane, Shown::Overlay(_)));
    let fit = fitted(&app, 1440.0, true);
    assert!(matches!(
        (fit.sidebar, fit.pane),
        (Shown::Docked(_), Shown::Docked(_))
    ));
}

#[test]
fn the_open_list_follows_selection_close_and_the_tab_chords() {
    let mut app = seed::project();
    assert_eq!(app.opened.ids(), [session_id(1), session_id(3)]);
    apply(&mut app, FrameIntent::SelectSession(session_id(4)));
    assert_eq!(app.opened.ids().len(), 3);
    apply(&mut app, FrameIntent::NextOpenSession);
    assert_eq!(app.current(), Some(&session_id(1)));
    apply(&mut app, FrameIntent::PrevOpenSession);
    assert_eq!(app.current(), Some(&session_id(4)));
    apply(&mut app, FrameIntent::CloseSession(session_id(4)));
    assert_eq!(app.current(), Some(&session_id(3)));
    assert!(
        app.open_sessions()
            .iter()
            .any(|o| o.selected && o.id == session_id(3))
    );
    apply(&mut app, FrameIntent::CloseOtherSessions(session_id(3)));
    apply(&mut app, FrameIntent::CloseSession(session_id(3)));
    assert_eq!(app.frame.main, MainArea::Home);
    assert!(app.opened.ids().is_empty());
}

#[test]
fn a_document_row_in_the_drive_opens_the_document() {
    let mut app = seed_work::three_columns();
    let row = app.work.drive.entries[0].id.clone();
    apply_drive(&mut app, DriveIntent::Open(row));
    assert!(matches!(
        app.work.pane.current(),
        Some(WorkSubject::Document { id, .. }) if id == fixtures::DOCUMENT
    ));
}
