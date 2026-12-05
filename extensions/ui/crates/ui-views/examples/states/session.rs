//! The open session every scene sits beside: a day of sessions in the
//! sidebar, the selected one's header, and its empty conversation with the
//! composer docked, so governance shows as the inspector of a real session
//! rather than a page of its own.

use systemprompt_models::session::{IdClock, SessionId};
use systemprompt_ui_screens::session_header::{
    ChangeSummary, HeaderState, RunPhase, SessionHeader,
};
use systemprompt_ui_screens::sidebar::{DayBucket, SessionEntry, SidebarModel, SidebarRow};

const TITLES: [&str; 6] = [
    "Fix the login flow",
    "Review the release notes",
    "Tidy the build cache",
    "Rotate the staging keys",
    "Quarterly access review",
    "Draft the onboarding guide",
];

pub(crate) struct Sessions {
    pub(crate) ids: Vec<SessionId>,
}

impl Sessions {
    pub(crate) fn new() -> Self {
        let clock = IdClock::new();
        Self {
            ids: TITLES.iter().map(|_| SessionId::mint(&clock)).collect(),
        }
    }

    pub(crate) fn open(&self) -> &SessionId {
        &self.ids[0]
    }

    // Why: three today, two yesterday and one last week, the first open.
    pub(crate) fn sidebar(&self, selected: bool) -> SidebarModel {
        let mut rows = vec![SidebarRow::Header(DayBucket::Today)];
        for (i, id) in self.ids.iter().enumerate() {
            if i == 3 {
                rows.push(SidebarRow::Header(DayBucket::Yesterday));
            }
            if i == 5 {
                rows.push(SidebarRow::Header(DayBucket::PreviousWeek));
            }
            rows.push(SidebarRow::Session(SessionEntry {
                id: id.clone(),
                title: Some(TITLES[i].to_owned()),
                depth: 0,
                has_children: false,
                expanded: false,
                selected: selected && i == 0,
                busy: false,
                last_activity: None,
                notice: None,
                mode: None,
            }));
        }
        SidebarModel::Rows(rows)
    }
}

pub(crate) fn header() -> HeaderState {
    HeaderState::Ready(SessionHeader {
        title: Some(TITLES[0].to_owned()),
        run: RunPhase::Idle,
        changes: ChangeSummary {
            additions: 42,
            deletions: 7,
            files: 3,
        },
        reverted: false,
        child: false,
        failed: false,
    })
}
