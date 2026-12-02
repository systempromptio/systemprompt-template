//! The frame reducer and seeds, checked without drawing: each intent moves
//! the state the way the harness would.

use systemprompt_harness::client::screen::frame::MainArea;
use systemprompt_harness::client::screen::governance::{Fix, SyncLine};
use systemprompt_harness::client::screen::session_header::HeaderState;
use systemprompt_harness::client::screen::sidebar::{EmptyList, SidebarModel, SidebarRow};
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::{Side, WorkIntent, WorkSubject};

use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::ComposerIntent;
use systemprompt_ui_views::docks::{ComposerSlot, DockIntent, composer_slot};
use systemprompt_ui_views::transcript::{
    ApprovalDecision, ApprovalPhase, ApprovalRecord, RowKind, RowRef, TranscriptIntent,
};

use super::seed::{self, session_id};
use super::session::{apply_c, apply_d, apply_t, held_calls};
use super::{FrameApp, TourCell, apply, seed_dock, seed_talk, with_cell};

fn sessions(app: &FrameApp) -> Vec<String> {
    match &app.sidebar {
        SidebarModel::Rows(rows) => rows
            .iter()
            .filter_map(|r| match r {
                SidebarRow::Session(s) => Some(s.id.as_ref().to_owned()),
                SidebarRow::Header(_) => None,
            })
            .collect(),
        SidebarModel::Empty(_) => Vec::new(),
    }
}

fn work(app: &mut FrameApp, intent: WorkIntent) {
    apply(app, FrameIntent::Work(intent));
}

#[test]
fn the_toggle_keeps_the_frame_title_bar_and_side_in_step() {
    let mut app = seed::project();
    work(&mut app, WorkIntent::ToggleSidebar);
    assert!(!app.frame.sidebar_open && !app.titlebar.sidebar_open && !app.work.sidebar.open);
    work(&mut app, WorkIntent::ToggleSidebar);
    assert!(app.frame.sidebar_open && app.titlebar.sidebar_open && app.work.sidebar.open);
    assert_eq!(app.work.last_opened, Side::Sidebar);
}

#[test]
fn selecting_opens_the_session_and_marks_its_row() {
    let mut app = seed::project();
    let id = app.id(2);
    apply(&mut app, FrameIntent::SelectSession(id.clone()));
    assert_eq!(app.frame.main, MainArea::Session(id.clone()));
    assert!(
        matches!(&app.header, HeaderState::Ready(h) if h.title.as_deref() == Some("Write the release notes"))
    );
    let SidebarModel::Rows(rows) = &app.sidebar else {
        panic!("rows")
    };
    let selected: Vec<_> = rows
        .iter()
        .filter_map(|r| match r {
            SidebarRow::Session(s) if s.selected => Some(s.id.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(selected, vec![id]);
}

#[test]
fn a_session_the_project_lacks_is_missing() {
    let mut app = seed::project();
    apply(&mut app, FrameIntent::SelectSession(session_id(99)));
    assert_eq!(app.header, HeaderState::Missing);
}

#[test]
fn a_child_is_listed_only_under_an_expanded_parent() {
    let mut app = seed::project();
    let child = app.id(1).as_ref().to_owned();
    assert!(!sessions(&app).contains(&child));
    let parent = app.id(0);
    apply(&mut app, FrameIntent::ToggleExpanded(parent));
    assert_eq!(sessions(&app)[1], child);
}

#[test]
fn clearing_the_search_lists_the_sessions_again() {
    let mut app = seed::no_matches();
    assert_eq!(app.sidebar, SidebarModel::Empty(EmptyList::NoMatches));
    apply(&mut app, FrameIntent::ClearSearch);
    assert_eq!(sessions(&app).len(), 3);
}

#[test]
fn a_fix_starts_a_sync_and_the_drive_opens_in_the_pane() {
    let mut app = seed::sync_failed();
    apply(&mut app, FrameIntent::FixSync(Fix::SyncNow));
    assert_eq!(app.sync, SyncLine::Syncing);
    apply(&mut app, FrameIntent::OpenDestination("drive".to_owned()));
    assert_eq!(app.destination.as_deref(), Some("drive"));
    assert!(app.work.side.open);
    assert_eq!(app.work.last_opened, Side::Pane);
    assert!(matches!(
        app.work.pane.current(),
        Some(WorkSubject::Destination(_))
    ));
    apply(
        &mut app,
        FrameIntent::OpenDestination("settings".to_owned()),
    );
    assert_eq!(app.destination.as_deref(), Some("settings"));
}

#[test]
fn a_seed_takes_the_cell_it_is_drawn_in() {
    assert_eq!(seed::project().brand, None);
    let cell = TourCell {
        brand: Embedded::Graphite,
        width: 390.0,
    };
    let app = with_cell(cell, seed::opened);
    assert_eq!(app.brand, Some(Embedded::Graphite));
    assert!(
        !app.drawer.is_open(),
        "a compact cell opens the session with the drawer shut"
    );
    assert_eq!(seed::project().brand, None);
}

#[test]
fn the_first_send_opens_a_new_session_with_the_prompt() {
    let mut app = seed::project();
    apply_c(
        &mut app,
        ComposerIntent::UseSuggestion(RowRef("1".to_owned())),
    );
    assert_eq!(app.talk.composer.draft.text, "Explain this project");
    apply_c(&mut app, ComposerIntent::Send);
    assert_eq!(app.frame.main, MainArea::Session(session_id(5)));
    assert!(app.talk.composer.is_empty() && app.talk.composer.is_streaming());
    assert!(!app.talk.transcript.rows.is_empty());
    assert_eq!(sessions(&app)[0], session_id(5).as_ref());
}

#[test]
fn an_empty_draft_sends_nothing_and_a_new_session_clears_the_composer() {
    let mut app = seed::opened();
    apply_c(&mut app, ComposerIntent::Send);
    assert!(!app.talk.composer.is_streaming());
    app.talk.composer.draft = TextEdit::new("kept");
    apply(&mut app, FrameIntent::NewSession);
    assert_eq!(app.frame.main, MainArea::Home);
    assert!(app.talk.composer.is_empty());
}

fn head(app: &FrameApp) -> String {
    app.talk
        .dock
        .head()
        .map(|h| h.id().to_owned())
        .unwrap_or_default()
}

fn decision(app: &FrameApp, call: &str) -> Option<ApprovalDecision> {
    app.talk
        .transcript
        .record(call)
        .and_then(ApprovalRecord::decision)
}

#[test]
#[expect(
    clippy::large_stack_arrays,
    reason = "a test fixture array, built once"
)]
fn the_transcript_never_holds_an_asking_approval() {
    let seeds = [
        seed_talk::approval(),
        seed_talk::approving(),
        seed_talk::approval_refused(),
        seed_dock::widening(),
        seed_dock::reason(),
        seed_dock::queue(),
        seed_dock::expanded(),
        seed_dock::question(),
    ];
    for app in seeds {
        let held = held_calls(&app.talk.dock);
        assert!(!held.is_empty(), "the docks hold the request");
        assert_eq!(app.talk.transcript.held, held);
        for row in &app.talk.transcript.rows.rows {
            if let RowKind::Approval { call } = &row.kind {
                assert!(
                    !held.contains(call),
                    "the rows draw held call {call} as decided"
                );
            }
        }
        assert!(
            app.talk
                .transcript
                .records
                .iter()
                .all(|r| !held.contains(&r.call))
        );
    }
}

#[test]
fn an_approval_confirmed_leaves_for_its_record_and_the_composer_returns() {
    let mut app = seed_talk::approval();
    let call = head(&app);
    apply_d(&mut app, DockIntent::Approve(RowRef(call.clone())));
    assert!(
        app.talk.transcript.is_held(&call),
        "held until the server takes it"
    );
    app.talk.confirm();
    assert!(matches!(
        composer_slot(&app.talk.dock),
        ComposerSlot::Composer
    ));
    assert!(app.talk.transcript.held.is_empty());
    assert_eq!(decision(&app, &call), Some(ApprovalDecision::Allowed));
    assert!(
        app.talk
            .transcript
            .rows
            .rows
            .iter()
            .any(|r| matches!(&r.kind, RowKind::Approval { call: c } if *c == call))
    );
}

#[test]
fn a_reason_typed_goes_with_the_deny() {
    let mut app = seed_dock::reason();
    let call = head(&app);
    apply_d(&mut app, DockIntent::deny(RowRef(call.clone())));
    let phase = app.talk.dock.approval(&call).map(|a| a.phase.clone());
    let feedback = Some(seed_dock::REASON.to_owned());
    assert_eq!(phase, Some(ApprovalPhase::Denying { feedback }));
    app.talk.confirm();
    assert_eq!(decision(&app, &call), Some(ApprovalDecision::Denied));
    assert!(matches!(
        composer_slot(&app.talk.dock),
        ComposerSlot::Composer
    ));
}

#[test]
fn always_allow_is_previewed_then_confirmed() {
    let mut app = seed_dock::widening();
    let call = head(&app);
    let phase = app.talk.dock.approval(&call).map(|a| a.phase.clone());
    assert_eq!(phase, Some(ApprovalPhase::Widening));
    apply_d(&mut app, DockIntent::ConfirmWiden(RowRef(call.clone())));
    app.talk.confirm();
    assert_eq!(decision(&app, &call), Some(ApprovalDecision::AllowedAlways));
}

#[test]
fn the_queue_steps_and_a_waiting_line_brings_its_request_forward() {
    let mut app = seed_dock::queue();
    let ids: Vec<String> = app
        .talk
        .dock
        .requests()
        .iter()
        .map(|r| r.id().to_owned())
        .collect();
    assert_eq!(ids.len(), 3);
    assert_eq!(head(&app), ids[0]);
    apply_d(&mut app, DockIntent::Next);
    assert_eq!(head(&app), ids[1]);
    apply_d(&mut app, DockIntent::Previous);
    assert_eq!(head(&app), ids[0]);
    apply_t(
        &mut app,
        TranscriptIntent::FocusHeld(RowRef(ids[2].clone())),
    );
    assert_eq!(head(&app), ids[2]);
    apply_d(&mut app, DockIntent::ToggleExpand);
    assert!(app.talk.dock.is_expanded());
}

#[test]
fn a_new_session_holds_nothing() {
    let mut app = seed_dock::queue();
    apply(&mut app, FrameIntent::NewSession);
    assert!(app.talk.dock.head().is_none());
    assert!(app.talk.transcript.held.is_empty());
}
