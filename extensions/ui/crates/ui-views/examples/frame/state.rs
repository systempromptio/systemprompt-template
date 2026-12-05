//! The frame's half of the example's state: a project with enough sessions
//! to fill the list, the open session's header and the drawers.

use std::path::PathBuf;
use std::sync::OnceLock;

use systemprompt_models::session::time::Ago;
use systemprompt_models::session::{IdClock, SessionId};
use systemprompt_screens::governance::SyncLine;
use systemprompt_ui_screens::frame::ProjectEntry;
use systemprompt_ui_screens::session_header::{
    ChangeSummary, HeaderState, RunPhase, SessionHeader,
};
use systemprompt_ui_screens::sidebar::{
    DayBucket, EmptyList, SessionEntry, SidebarModel, SidebarRow,
};
use systemprompt_ui_views::components::drawer::DrawerState;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::work::{ColumnDrag, WorkIntent};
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
    pub(crate) drawer: DrawerState,
    pub(crate) columns: ColumnDrag,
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
            drawer: DrawerState::default(),
            columns: ColumnDrag::default(),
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
            changes: ChangeSummary {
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
                last_activity: None,
                notice: None,
                mode: None,
            }));
        }
        SidebarModel::Rows(rows)
    }
}

pub(crate) fn apply(state: &mut FrameDemo, intent: FrameIntent) {
    match intent {
        FrameIntent::Work(WorkIntent::ToggleSidebar) => {
            state.open = !state.open;
            state.drawer.toggle();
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
