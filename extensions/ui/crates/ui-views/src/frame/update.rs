//! The desktop update as the window shows it: where it stands
//! ([`UpdateLine`]), the version running and whether release notes are kept
//! ([`UpdateView`]), and what the title bar's status control draws for it
//! beside the sync ([`StatusMark`]): the more urgent of the two, a sync
//! failure always first.

use systemprompt_screens::governance::SyncLine;
use systemprompt_ui_components::feedback::Tone;

/// Where the update stands, as the host reduces its updater's phase.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UpdateLine {
    #[default]
    Idle,
    // Why: the one line that says why this build does not update itself.
    Disabled(String),
    Checking,
    UpToDate,
    Available {
        version: String,
    },
    Downloading {
        version: String,
        received: u64,
        total: u64,
    },
    Ready {
        version: String,
    },
    Installing {
        version: String,
    },
    Failed(String),
}

impl UpdateLine {
    // Why: the share of the download received, 0 to 1; a total of zero has
    // received nothing it can measure.
    #[must_use]
    pub fn fraction(&self) -> Option<f32> {
        match self {
            Self::Downloading {
                received, total, ..
            } => Some(if *total == 0 {
                0.0
            } else {
                (*received as f64 / *total as f64).clamp(0.0, 1.0) as f32
            }),
            _ => None,
        }
    }

    #[must_use]
    pub fn percent(&self) -> Option<u8> {
        self.fraction().map(|f| (f * 100.0).floor() as u8)
    }
}

/// The update as the bar, the flyout and Settings read it.
///
/// `error` is the last step's failure, shown beside the phase it went back to;
/// `snoozed` is Later pressed on a ready update, which leaves the bar's pill
/// out until the next launch.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UpdateView {
    pub current: String,
    pub channel: String,
    pub line: UpdateLine,
    pub error: Option<String>,
    pub notes: bool,
    pub snoozed: bool,
}

/// What the title bar's status control draws.
#[derive(Debug, Clone, Copy, PartialEq)]
#[expect(
    variant_size_differences,
    reason = "eight bytes against one; boxing a Copy mark would only add a pointer"
)]
pub enum StatusMark {
    Dot(Tone),
    Progress { fraction: f32, percent: u8 },
    Pill { busy: bool },
}

impl StatusMark {
    // Why: the bar keeps the sync dot unless the update needs the person: a
    // download in flight, a ready or installing update, a failed step. A
    // check never changes it, so the dot does not flicker every ten minutes.
    #[must_use]
    pub fn of(sync: Option<SyncLine>, update: &UpdateView) -> Self {
        if sync.is_some_and(|line| line.failure().is_some()) {
            return Self::Dot(Tone::Danger);
        }
        match &update.line {
            UpdateLine::Downloading { .. } => Self::Progress {
                fraction: update.line.fraction().unwrap_or_default(),
                percent: update.line.percent().unwrap_or_default(),
            },
            UpdateLine::Ready { .. } if !update.snoozed => Self::Pill { busy: false },
            UpdateLine::Installing { .. } => Self::Pill { busy: true },
            UpdateLine::Failed(_) => Self::Dot(Tone::Warning),
            _ if update.error.is_some() => Self::Dot(Tone::Warning),
            _ => Self::Dot(sync.map_or(Tone::Neutral, sync_tone)),
        }
    }

    // Why: whether the update, not the sync, chose the mark; with the
    // sidebar open the bar draws only such a mark, the foot keeping the dot.
    #[must_use]
    pub fn urgent(sync: Option<SyncLine>, update: &UpdateView) -> bool {
        let quiet = Self::Dot(sync.map_or(Tone::Neutral, sync_tone));
        let failed = sync.is_some_and(|line| line.failure().is_some());
        !failed && Self::of(sync, update) != quiet
    }
}

#[must_use]
pub(crate) const fn sync_tone(line: SyncLine) -> Tone {
    match line {
        SyncLine::Synced { .. } => Tone::Success,
        SyncLine::Syncing | SyncLine::Waiting => Tone::Info,
        SyncLine::Failed { .. } => Tone::Danger,
        SyncLine::SignedOut | SyncLine::Inactive | SyncLine::NoSync => Tone::Neutral,
    }
}
