//! The frame reducer and seeds, checked without drawing: each intent moves
//! the state the way the harness would.

use systemprompt_harness::client::screen::frame::MainArea;
use systemprompt_harness::client::screen::governance::{Fix, SyncLine};
use systemprompt_harness::client::screen::session_header::HeaderState;
use systemprompt_harness::client::screen::sidebar::{EmptyList, SidebarModel, SidebarRow};
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::frame::FrameIntent;

use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::ComposerIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::seed::{self, session_id};
use super::session::apply_c;
use super::{FrameApp, TourCell, apply, with_cell};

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

#[test]
fn the_toggle_keeps_the_frame_and_title_bar_in_step() {
    let mut app = seed::project();
    apply(&mut app, FrameIntent::ToggleSidebar);
    assert!(!app.frame.sidebar_open && !app.titlebar.sidebar_open);
    apply(&mut app, FrameIntent::ToggleSidebar);
    assert!(app.frame.sidebar_open && app.titlebar.sidebar_open);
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
fn a_fix_starts_a_sync_and_the_inspector_and_destinations_answer() {
    let mut app = seed::sync_failed();
    apply(&mut app, FrameIntent::FixSync(Fix::SyncNow));
    assert_eq!(app.sync, SyncLine::Syncing);
    apply(&mut app, FrameIntent::ToggleInspector);
    assert!(app.inspector && app.inspector_drawer.is_open());
    apply(&mut app, FrameIntent::OpenDestination("drive".to_owned()));
    assert_eq!(app.destination.as_deref(), Some("drive"));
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
