//! What the Scheduled views read.
//!
//! A scheduled routine as a row of the list,
//! its schedule (a five-field cron in an IANA zone), its last and next run,
//! the detail's facts, its recent runs and the history of its changes. The
//! host maps core's routine types onto these; nothing here reads core.

use systemprompt_ui_components::locale::{Elapsed, Locale};
use systemprompt_ui_components::multiselect::Pick;

use crate::row::RowRef;

/// The list's tabs, as Dynwork draws them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ScheduledTab {
    #[default]
    Mine,
    Shared,
    Cloud,
    Paused,
}

impl ScheduledTab {
    pub const ALL: [Self; 4] = [Self::Mine, Self::Shared, Self::Cloud, Self::Paused];
}

/// Where a routine runs: on this computer or in the cloud.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RoutinePlace {
    #[default]
    Local,
    Cloud,
}

/// The routine's own state, as its backend keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RoutineState {
    #[default]
    Active,
    Paused,
    Finished,
    Error,
}

/// The state of one run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RoutineRunState {
    Queued,
    Running,
    Ok,
    Late,
    Failed,
    Blocked,
    Missed,
    Skipped,
    Cancelled,
}

impl RoutineRunState {
    #[must_use]
    pub const fn is_live(self) -> bool {
        matches!(self, Self::Queued | Self::Running)
    }

    #[must_use]
    pub const fn is_broken(self) -> bool {
        matches!(self, Self::Failed | Self::Blocked)
    }
}

/// A five-field cron and the IANA zone it reads its hours in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronSchedule {
    pub cron: String,
    pub zone: String,
}

/// A time ahead, rounded down to the largest whole unit it fills.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Until {
    Now,
    Minutes(u64),
    Hours(u64),
    Days(u64),
}

impl Until {
    #[must_use]
    pub const fn from_seconds(seconds: u64) -> Self {
        let minutes = seconds / 60;
        if minutes == 0 {
            Self::Now
        } else if minutes < 60 {
            Self::Minutes(minutes)
        } else if minutes < 1440 {
            Self::Hours(minutes / 60)
        } else {
            Self::Days(minutes / 1440)
        }
    }

    const fn minutes(self) -> u64 {
        match self {
            Self::Now => 0,
            Self::Minutes(n) => n,
            Self::Hours(n) => n * 60,
            Self::Days(n) => n * 1440,
        }
    }

    #[must_use]
    pub const fn sooner(self, other: Self) -> bool {
        self.minutes() < other.minutes()
    }
}

/// A routine's last run as the list shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LastRun {
    // Why: `None` when the host knows when it last ran, not how it ended.
    pub state: Option<RoutineRunState>,
    pub ago: Elapsed,
}

/// One scheduled routine as a row of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutineRow {
    pub id: RowRef,
    pub name: String,
    pub owner: String,
    pub mine: bool,
    pub shared: bool,
    pub place: RoutinePlace,
    pub state: RoutineState,
    pub schedule: Option<CronSchedule>,
    pub last: Option<LastRun>,
    pub next: Option<Until>,
    // Why: the fires in a row that started no run, for a host that counts
    // them; none otherwise.
    pub failures: u32,
    pub unread: bool,
    // Why: a local task another device runs, or none does, which this
    // computer may take over.
    pub elsewhere: bool,
}

/// Who draws a page's title and its way back: the page itself, or a host
/// whose own bar holds both and presents a row's menu itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PageChrome {
    #[default]
    InPage,
    Host,
}

/// Where the list's or the detail's read stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ScheduledLoad {
    #[default]
    Loading,
    Ready,
    Offline,
    Refused {
        reason: String,
    },
    Failed {
        cause: String,
    },
}

/// The column the list is sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RoutineSort {
    #[default]
    Name,
    NextRun,
    LastRun,
}

/// The list's sort: its column and whether it runs backwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ListOrder {
    pub by: RoutineSort,
    pub descending: bool,
}

/// The confirm the list or the detail is asking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeleteAsk {
    One(RowRef),
    Selected,
}

/// The status chips' states the filter offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatusFilter {
    Active,
    Paused,
    Failing,
    Running,
}

impl StatusFilter {
    pub const ALL: [Self; 4] = [Self::Active, Self::Paused, Self::Failing, Self::Running];

    #[must_use]
    pub const fn value(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Paused => "paused",
            Self::Failing => "failing",
            Self::Running => "running",
        }
    }
}

/// The Scheduled list: its read, tab, rows, filters, sort, selection, the
/// row whose menu is open and the delete it asks to confirm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledList {
    pub locale: Locale,
    pub chrome: PageChrome,
    pub load: ScheduledLoad,
    pub tab: ScheduledTab,
    pub rows: Vec<RoutineRow>,
    pub search: String,
    pub states: Pick,
    pub owners: Pick,
    pub order: ListOrder,
    pub selected: Vec<RowRef>,
    pub menu: Option<RowRef>,
    pub confirm: Option<DeleteAsk>,
}

/// What changed in one entry of a routine's history.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RoutineChange {
    Created,
    Edited,
    ScheduleChanged,
    PromptChanged,
    Paused,
    Resumed,
}

/// One entry of the history of changes: who changed what, and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeEntry {
    pub id: RowRef,
    pub who: String,
    pub change: RoutineChange,
    pub ago: Elapsed,
}

/// One recent run of the detail's summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunSummary {
    pub id: RowRef,
    pub state: RoutineRunState,
    pub ago: Elapsed,
    pub minutes: Option<u64>,
}

/// The detail page of one routine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledDetail {
    pub locale: Locale,
    pub chrome: PageChrome,
    pub load: ScheduledLoad,
    pub routine: RoutineRow,
    pub prompt: String,
    pub agent: String,
    pub model: String,
    pub credentials: Vec<String>,
    pub runs: Vec<RunSummary>,
    pub history: Vec<ChangeEntry>,
    pub confirm: bool,
    pub busy: bool,
}
