//! The screen state each model is in, always one it declares.

use systemprompt::screens::states::{ScreenState, ScreenStates};
use systemprompt_ui_screens::session_header::{
    ChangeSummary, HeaderState, RunPhase, SessionHeader,
};
use systemprompt_ui_screens::sidebar::{EmptyList, SessionEntry, SidebarModel, SidebarRow};

use crate::support::id;

fn declared<M: ScreenStates>(model: &M) -> ScreenState {
    let state = model.screen_state();
    assert!(M::STATES.contains(&state), "{state:?} is not declared");
    state
}

#[test]
fn the_sidebar_loads_empties_and_lists() {
    let row = SidebarRow::Session(SessionEntry {
        id: id(1),
        title: None,
        depth: 0,
        has_children: false,
        expanded: false,
        selected: false,
        busy: false,
        last_activity: None,
        notice: None,
        mode: None,
    });
    assert_eq!(
        declared(&SidebarModel::Empty(EmptyList::Loading)),
        ScreenState::Loading
    );
    assert_eq!(
        declared(&SidebarModel::Empty(EmptyList::NoSessions)),
        ScreenState::Empty
    );
    assert_eq!(
        declared(&SidebarModel::Empty(EmptyList::NoMatches)),
        ScreenState::Empty
    );
    assert_eq!(declared(&SidebarModel::Rows(vec![row])), ScreenState::Ready);
}

fn header(run: RunPhase) -> HeaderState {
    HeaderState::Ready(SessionHeader {
        title: None,
        run,
        changes: ChangeSummary::default(),
        reverted: false,
        child: false,
        failed: false,
    })
}

#[test]
fn the_header_streams_while_a_run_is_in_flight() {
    assert_eq!(declared(&HeaderState::Loading), ScreenState::Loading);
    assert_eq!(declared(&HeaderState::Missing), ScreenState::Empty);
    assert_eq!(declared(&header(RunPhase::Idle)), ScreenState::Ready);
    assert_eq!(declared(&header(RunPhase::Busy)), ScreenState::Streaming);
    assert_eq!(
        declared(&header(RunPhase::Retry {
            attempt: 1,
            next_ms: 10
        })),
        ScreenState::Streaming
    );
}
