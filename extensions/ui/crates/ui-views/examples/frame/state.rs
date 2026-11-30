//! The example's state and its scenes: a project with enough sessions to
//! fill the list, and one named starting state per frame state.

use std::path::PathBuf;
use std::sync::OnceLock;

use systemprompt_device::view::SyncErrorKind;
use systemprompt_engine::store::{DiffSummary, IdClock, SessionId};
use systemprompt_harness::client::screen::frame::ProjectEntry;
use systemprompt_harness::client::screen::governance::{Ago, SyncLine};
use systemprompt_harness::client::screen::session_header::{HeaderState, RunPhase, SessionHeader};
use systemprompt_harness::client::screen::sidebar::{
    DayBucket, EmptyList, SessionEntry, SidebarModel, SidebarRow,
};
use systemprompt_ui_views::components::drawer::DrawerState;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::{FrameIntent, SizeClass};

pub(crate) const TITLES: &[&str] = &[
    "Fix the login flow",
    "Write the release notes",
    "Review the sync errors",
    "Plan the phone build",
    "Audit the gateway routes",
    "Draft the pricing page",
    "Tune the retry policy",
    "Migrate the session store",
    "Map the approval flow",
    "Trim the bundle size",
    "Profile the cold start",
    "Port the theme tokens",
    "Check the contrast ratios",
    "Rename the billing module",
    "Write the upgrade guide",
    "Sort the flaky tests",
    "Index the audit table",
];

pub(crate) static CLASS: OnceLock<SizeClass> = OnceLock::new();
pub(crate) static WIDTH: OnceLock<f32> = OnceLock::new();

pub(crate) const LONG: &str =
    "A session title long enough that neither the sidebar nor the header can show all of it";

pub(crate) struct FrameDemo {
    pub(crate) ids: Vec<SessionId>,
    pub(crate) titles: Vec<Option<String>>,
    pub(crate) selected: Option<usize>,
    pub(crate) empty: Option<EmptyList>,
    pub(crate) open: bool,
    pub(crate) header: Option<HeaderState>,
    pub(crate) project: Option<ProjectEntry>,
    pub(crate) sync: SyncLine,
    pub(crate) compact: bool,
    pub(crate) inspector: bool,
    pub(crate) drawer: DrawerState,
    pub(crate) inspector_drawer: DrawerState,
    pub(crate) search: TextEdit,
}

impl Default for FrameDemo {
    fn default() -> Self {
        let clock = IdClock::new();
        Self {
            ids: (0..=TITLES.len())
                .map(|_| SessionId::mint(&clock))
                .collect(),
            titles: TITLES
                .iter()
                .map(|t| Some((*t).to_owned()))
                .chain([None])
                .collect(),
            selected: None,
            empty: None,
            // Why: on a phone the session list is a drawer that starts shut.
            open: !CLASS.get().is_some_and(|c| c.is_compact()),
            header: None,
            project: Some(ProjectEntry {
                name: "enterprise-demo".to_owned(),
                directory: PathBuf::from(
                    "/home/someone/work/clients/enterprise/projects/enterprise-demo",
                ),
            }),
            sync: SyncLine::Synced {
                ago: Ago::Minutes(5),
            },
            compact: false,
            inspector: false,
            drawer: DrawerState::default(),
            inspector_drawer: DrawerState::default(),
            search: TextEdit::default(),
        }
    }
}

impl FrameDemo {
    pub(crate) fn select(&mut self, i: usize) {
        self.selected = Some(i);
        self.header = Some(HeaderState::Ready(SessionHeader {
            title: self.titles[i].clone(),
            run: if i == 1 {
                RunPhase::Busy
            } else {
                RunPhase::Idle
            },
            changes: DiffSummary {
                additions: 42,
                deletions: 7,
                files: 3,
            },
            reverted: false,
            child: false,
            failed: false,
        }));
    }

    pub(crate) fn sidebar(&self) -> SidebarModel {
        if let Some(why) = self.empty {
            return SidebarModel::Empty(why);
        }
        let mut rows = vec![SidebarRow::Header(DayBucket::Today)];
        for (i, id) in self.ids.iter().enumerate() {
            if i == 4 {
                rows.push(SidebarRow::Header(DayBucket::Yesterday));
            }
            if i == 9 {
                rows.push(SidebarRow::Header(DayBucket::PreviousWeek));
            }
            rows.push(SidebarRow::Session(SessionEntry {
                id: id.clone(),
                title: self.titles[i].clone(),
                depth: u8::from(i == 2),
                has_children: i == 1,
                expanded: i == 1,
                selected: self.selected == Some(i),
                busy: i == 1,
            }));
        }
        SidebarModel::Rows(rows)
    }
}

pub(crate) fn apply(state: &mut FrameDemo, intent: FrameIntent) {
    match intent {
        FrameIntent::ToggleSidebar => {
            state.open = !state.open;
            state.drawer.toggle();
        },
        FrameIntent::ToggleInspector => {
            state.inspector = !state.inspector;
            state.inspector_drawer.toggle();
        },
        FrameIntent::SelectSession(id) => {
            if let Some(i) = state.ids.iter().position(|known| *known == id) {
                state.select(i);
                if CLASS.get().is_some_and(|c| c.is_compact()) {
                    state.open = false;
                    state.drawer.close();
                }
            }
        },
        _ => {},
    }
}


pub(crate) type Scene = (&'static str, fn(&mut FrameDemo));

pub(crate) const SCENES: &[Scene] = &[
    ("default", |_| {}),
    ("selected", |s| s.select(1)),
    ("header-loading", |s| {
        s.select(0);
        s.header = Some(HeaderState::Loading);
    }),
    ("header-missing", |s| {
        s.select(0);
        s.header = Some(HeaderState::Missing);
    }),
    ("loading", |s| s.empty = Some(EmptyList::Loading)),
    ("no-sessions", |s| s.empty = Some(EmptyList::NoSessions)),
    ("no-matches", |s| s.empty = Some(EmptyList::NoMatches)),
    ("collapsed", |s| {
        s.open = false;
        s.select(0);
    }),
    ("sync-failed", |s| {
        s.sync = SyncLine::Failed {
            kind: SyncErrorKind::Unreachable,
            ago: Ago::Minutes(2),
        }
    }),
    ("empty-project", |s| {
        s.project = None;
        s.empty = Some(EmptyList::NoSessions);
    }),
    ("long-names", |s| {
        s.titles[0] = Some(LONG.to_owned());
        if let Some(project) = s.project.as_mut() {
            project.name = "a-project-with-a-very-long-name-indeed".to_owned();
            project.directory = PathBuf::from(format!(
                "/home/someone/{}/enterprise-demo",
                "nested/".repeat(12)
            ));
        }
        s.select(0);
    }),
    ("drawer-open", |s| {
        s.open = true;
        s.drawer.open();
    }),
    ("inspector-open", |s| {
        s.inspector_drawer.open();
        s.select(1);
        s.inspector = true;
        s.open = true;
    }),
    ("compact", |s| {
        s.compact = true;
        s.sync = SyncLine::Failed {
            kind: SyncErrorKind::Refused,
            ago: Ago::JustNow,
        };
    }),
];
