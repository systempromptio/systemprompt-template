//! Seeds for the frame's tour states, built from core's screen models:
//!
//! one project of four sessions (a parent with a subagent's child, a running
//! session and one from yesterday) and the states the frame can be found in.

use std::path::PathBuf;

use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::frame::{
    FrameModel, MainArea, ProjectEntry, TitleBarModel,
};
use systemprompt_harness::client::screen::governance::{Ago, InstanceName, SyncLine};
use systemprompt_harness::client::screen::session_header::{
    ChangeSummary, HeaderState, RunPhase, SessionHeader,
};
use systemprompt_harness::client::screen::sidebar::{
    DayBucket, EmptyList, SessionEntry, SidebarModel,
};
use systemprompt_ui_views::components::drawer::DrawerState;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::WorkIntent;

pub use super::seed_sync::{sync_failed, sync_offline, sync_refused, syncing};
use super::{Conversation, FrameApp, Known, Work, apply, fixtures, tour_cell};
use systemprompt_ui_views::frame::SizeClass;

const LONG: &str = "Move every billing webhook onto the signed delivery queue and retire the legacy poller before the quarter closes";

// Why: ids are fixed so a state's keys (session-<id>) are the same on every
// run; each is a valid session id, its prefix and 26 hex digits.
#[expect(
    clippy::panic,
    reason = "a fixture id that does not parse fails the tour at once"
)]
pub fn session_id(n: u64) -> SessionId {
    SessionId::parse(&format!("ses_{n:026x}")).unwrap_or_else(|e| panic!("{e}"))
}

fn header(title: &str, run: RunPhase, files: u64, child: bool) -> SessionHeader {
    SessionHeader {
        title: Some(title.to_owned()),
        run,
        changes: ChangeSummary {
            additions: files * 9,
            deletions: files * 2,
            files,
        },
        reverted: false,
        child,
        failed: false,
    }
}

pub fn known(n: u64, title: &str, parent: Option<u64>, day: DayBucket, busy: bool) -> Known {
    let run = if busy { RunPhase::Busy } else { RunPhase::Idle };
    Known {
        entry: SessionEntry {
            id: session_id(n),
            title: Some(title.to_owned()),
            depth: u8::from(parent.is_some()),
            has_children: n == 1,
            expanded: false,
            selected: false,
            busy,
            last_activity: None,
            notice: None,
            mode: None,
        },
        parent: parent.map(session_id),
        day,
        header: header(title, run, if busy { 0 } else { 2 }, parent.is_some()),
    }
}

fn project_entry(name: &str) -> ProjectEntry {
    ProjectEntry {
        name: name.to_owned(),
        directory: PathBuf::from(format!("/home/someone/work/clients/enterprise/{name}")),
    }
}

// Why: the base every seed starts from. The project open, signed in and synced,
// with its four sessions listed, two of them open at the sidebar's head,
// and the working pane closed over the fixture's Drive, proposals and
// artifacts.
pub fn project() -> FrameApp {
    let sessions = vec![
        known(1, "Fix the login flow", None, DayBucket::Today, false),
        known(
            2,
            "Read the auth middleware",
            Some(1),
            DayBucket::Today,
            false,
        ),
        known(3, "Write the release notes", None, DayBucket::Today, true),
        known(
            4,
            "Draft the migration plan",
            None,
            DayBucket::Yesterday,
            false,
        ),
    ];
    let cell = tour_cell();
    let mut app = FrameApp {
        brand: cell.map(|c| c.brand),
        frame: FrameModel {
            gated: false,
            sidebar_open: true,
            main: MainArea::Home,
        },
        titlebar: TitleBarModel {
            sidebar_open: true,
            project: Some(project_entry("enterprise-demo")),
            projects: 2,
            signed_in: true,
        },
        sidebar: SidebarModel::Empty(EmptyList::Loading),
        list_failed: None,
        header: HeaderState::Loading,
        sync: SyncLine::Synced {
            ago: Ago::Minutes(5),
        },
        instance: Some(InstanceName::Label("Production".to_owned())),
        sessions,
        // Why: the class follows the width as core's does, so a cell drawn
        // at 1280 points lays out as the Wide window it is.
        size: cell.map(|c| SizeClass::from_width(c.width)),
        width: cell.map(|c| c.width),
        drawer: DrawerState::default(),
        opened: [session_id(1), session_id(3)].into_iter().collect(),
        work: Work {
            drive: fixtures::drive(),
            preview: Some(fixtures::preview()),
            proposals: [(fixtures::DOCUMENT.to_owned(), fixtures::proposals())].into(),
            artifacts: fixtures::artifacts(),
            ..Work::default()
        },
        search: TextEdit::default(),
        destination: None,
        approvals: Some(2),
        inbox: Some(5),
        talk: Conversation::default(),
        app_menu: false,
    };
    app.sidebar = app.rows();
    // Why: on a phone the session list is a drawer that starts shut.
    let open = !app.compact();
    app.set_open(open);
    app
}

// Why: the keyboard states start from the window every other state does,
// its instance named in the sidebar's foot, so a Tab walk meets the stops a
// person's does. The instance left the title bar for the foot, so it no
// longer changes the bar's stops between size classes.
pub fn keyboard() -> FrameApp {
    project()
}

pub fn opened() -> FrameApp {
    let mut app = project();
    let id = app.id(0);
    apply(&mut app, FrameIntent::SelectSession(id));
    app
}

// Why: a state about the session list shows it at every size: at Compact
// that is the drawer, open.
fn show_list(mut app: FrameApp) -> FrameApp {
    if app.compact() {
        app.drawer.open();
        app.frame.sidebar_open = true;
        app.titlebar.sidebar_open = true;
    }
    app
}

pub fn listed() -> FrameApp {
    show_list(project())
}

pub fn keyboard_list() -> FrameApp {
    show_list(keyboard())
}

pub fn empty_project() -> FrameApp {
    let mut app = listed();
    app.sessions.clear();
    app.sidebar = SidebarModel::Empty(EmptyList::NoSessions);
    app
}

pub fn sessions_loading() -> FrameApp {
    let mut app = listed();
    app.sidebar = SidebarModel::Empty(EmptyList::Loading);
    app
}

pub fn no_matches() -> FrameApp {
    let mut app = listed();
    app.sidebar = SidebarModel::Empty(EmptyList::NoMatches);
    app
}

pub fn collapsed() -> FrameApp {
    let mut app = project();
    if !app.compact() {
        apply(&mut app, FrameIntent::Work(WorkIntent::ToggleSidebar));
    }
    app
}

pub fn no_project() -> FrameApp {
    let mut app = empty_project();
    app.titlebar.project = None;
    app
}

pub fn header_loading() -> FrameApp {
    let mut app = project();
    let id = app.id(0);
    apply(&mut app, FrameIntent::SelectSession(id));
    app.header = HeaderState::Loading;
    app
}

// Why: a session id the project does not hold, as after a deletion.
pub fn header_missing() -> FrameApp {
    let mut app = project();
    apply(&mut app, FrameIntent::SelectSession(session_id(99)));
    app
}

// Why: long names everywhere the frame cuts text: the project, its
// directory, the instance, a session's title in the sidebar and the header.
pub fn long_names() -> FrameApp {
    let mut app = project();
    app.titlebar.project = Some(project_entry(
        "enterprise-demo-platform-migration-workstream",
    ));
    app.instance = Some(InstanceName::LabelAndHost {
        label: "Production EU West".to_owned(),
        host: "governance.eu-west.enterprise.example".to_owned(),
    });
    app.sessions[0].entry.title = Some(LONG.to_owned());
    app.sessions[0].header.title = Some(LONG.to_owned());
    let id = app.id(0);
    apply(&mut app, FrameIntent::SelectSession(id));
    app
}

// Why: old row 39 asks for a subagent's session under its expanded parent,
// here on its second attempt after a failure, with a long title.
pub fn nested_header() -> FrameApp {
    let mut app = project();
    let parent = app.id(0);
    apply(&mut app, FrameIntent::ToggleExpanded(parent));
    app.sessions[1].header.title = Some(LONG.to_owned());
    app.sessions[1].header.failed = true;
    app.sessions[1].header.run = RunPhase::Retry {
        attempt: 2,
        next_ms: 4_000,
    };
    let id = app.id(1);
    apply(&mut app, FrameIntent::SelectSession(id));
    app
}

// Why: neither side open over a session, so the conversation takes the
// window and the reading column re-centres in it.
pub fn collapsed_reading() -> FrameApp {
    let mut app = opened();
    if !app.compact() {
        apply(&mut app, FrameIntent::Work(WorkIntent::ToggleSidebar));
    }
    app
}
