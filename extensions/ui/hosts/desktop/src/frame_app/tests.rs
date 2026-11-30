use systemprompt_harness::client::screen::frame::MainArea;
use systemprompt_harness::client::screen::governance::{Fix, SyncLine};
use systemprompt_harness::client::screen::session_header::HeaderState;
use systemprompt_harness::client::screen::sidebar::{EmptyList, SidebarModel, SidebarRow};
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::frame::FrameIntent;

use super::seed::{self, session_id};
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
fn a_fix_starts_a_sync_and_the_switcher_opens_and_closes() {
    let mut app = seed::sync_failed();
    apply(&mut app, FrameIntent::FixSync(Fix::SyncNow));
    assert_eq!(app.sync, SyncLine::Syncing);
    apply(&mut app, FrameIntent::OpenProjectSwitcher);
    assert!(app.switcher_open);
    super::close_switcher(&mut app);
    assert!(!app.switcher_open);
}

#[test]
fn a_seed_takes_the_cell_it_is_drawn_in() {
    assert_eq!(seed::project().brand, None);
    let cell = TourCell {
        brand: Embedded::Graphite,
        compact: true,
    };
    let app = with_cell(cell, seed::opened);
    assert_eq!(app.brand, Some(Embedded::Graphite));
    assert!(
        !app.frame.sidebar_open,
        "a compact cell opens the session over the list"
    );
    assert_eq!(seed::project().brand, None);
}
