//! What the instances views read, as plain values the host fills from core's
//! accounts: each view draws them and nothing else.

use systemprompt_ui_components::locale::Locale;

use crate::governance::PageLoad;
use crate::transcript::RowRef;

/// Why a sign-in needs doing again: the instance said it expired, revoked
/// it, refused it, or the person's session it brought ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LapseCause {
    Expired,
    Revoked,
    Refused,
    SessionEnded,
}

/// How one instance stands on this device.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum InstanceStatus {
    #[default]
    Checking,
    SignedIn,
    Lapsed(LapseCause),
    // Why: the device link still works, so scheduled tasks run on; chats
    // and the Drive wait for the person to sign in again.
    PersonExpired,
    Unreachable,
    TooOld {
        version: String,
        needs: String,
    },
    SignedOut,
}

/// One instance in the list: its id, the name the person gave it or its
/// own, its host, who is signed in and how it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstanceRow {
    pub id: RowRef,
    pub label: String,
    pub host: String,
    pub user: Option<String>,
    pub status: InstanceStatus,
    pub active: bool,
    pub synced: Option<Synced>,
}

// Why: when an instance last synced, read relative to now: under a minute
// is just now, then minutes, then hours, and past a day the clock time the
// host wrote in the person's locale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Synced {
    JustNow,
    Minutes(u32),
    Hours(u32),
    At(String),
}

const MINUTE: i64 = 60;
const HOUR: i64 = 3_600;
const DAY: i64 = 86_400;

impl Synced {
    #[must_use]
    pub fn since(seconds: i64, clock: impl FnOnce() -> String) -> Self {
        let whole = |unit: i64| u32::try_from(seconds / unit).unwrap_or(u32::MAX);
        match seconds {
            s if s < MINUTE => Self::JustNow,
            s if s < HOUR => Self::Minutes(whole(MINUTE)),
            s if s < DAY => Self::Hours(whole(HOUR)),
            _ => Self::At(clock()),
        }
    }
}

/// Where adding an instance by its address stands: nothing typed, an
/// address that does not read, a probe in flight, what it answered, or the
/// sign-in it started.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum AddProbe {
    #[default]
    Idle,
    Invalid(super::UrlProblem),
    Probing,
    Reachable {
        host: String,
    },
    Unreachable,
    TooOld {
        version: String,
        needs: String,
    },
    Refused,
    Connecting,
}

/// Why a new name was not kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenameProblem {
    Empty,
    Taken,
}

/// The Instances page's model.
///
/// It holds the read's state, the rows in the person's order, the add
/// dialog while it is open, the row whose name is edited, the row whose menu is
/// open, the row asked to be removed, the row an action runs on and the
/// cause of the last action that failed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InstancesPage {
    pub load: PageLoad,
    pub rows: Vec<InstanceRow>,
    pub adding: Option<AddProbe>,
    pub renaming: Option<RowRef>,
    pub rename_problem: Option<RenameProblem>,
    pub menu: Option<RowRef>,
    pub removing: Option<RowRef>,
    pub busy: Option<RowRef>,
    pub failed: Option<String>,
    pub locale: Locale,
}

impl InstancesPage {
    #[must_use]
    pub fn row(&self, id: &RowRef) -> Option<&InstanceRow> {
        self.rows.iter().find(|r| r.id == *id)
    }
}

/// An instance as the pill and its menu name it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PillInstance {
    pub id: RowRef,
    pub label: String,
    pub status: InstanceStatus,
}

/// The instance pill: the active instance (none before one is), the others
/// it offers to switch to, whether its menu is open and whether the
/// person's session ends within a day.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PillModel {
    pub current: Option<PillInstance>,
    pub others: Vec<PillInstance>,
    pub open: bool,
    pub ending_soon: bool,
    pub locale: Locale,
}

/// How a sign-in again ended when it did not end signed in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SignInOutcome {
    Denied,
    TimedOut,
    Unreachable,
    Failed,
}

/// The lapse banner: the instance, why, whether the browser sign-in is
/// waiting, how the last one ended, and whether switching or dismissing is
/// offered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LapseNotice {
    pub id: RowRef,
    pub label: String,
    pub cause: LapseCause,
    pub waiting: bool,
    pub outcome: Option<SignInOutcome>,
    pub can_switch: bool,
    pub dismissible: bool,
    pub locale: Locale,
}

/// The dialog shown once per session when the person's session ends within
/// a day: `until` is the end as the host wrote it in the person's locale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpiryNotice {
    pub id: RowRef,
    pub until: String,
    pub renewing: bool,
    pub outcome: Option<SignInOutcome>,
    pub locale: Locale,
}
