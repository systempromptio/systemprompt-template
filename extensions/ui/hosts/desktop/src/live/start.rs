//! What the live window starts from.

use std::path::PathBuf;

use chrono::{DateTime, Utc};
use systemprompt_device::accounts::AccountsSnapshot;

use super::update::UpdatePolicy;
use super::{Drafts, Prefs};

/// What the window starts from: the accounts as saved,
///
/// the project the sessions belong to (none until the person chooses a folder),
/// the saved window, the drafts left unsent and the brand's default instance
/// (none on a release channel, where the gate asks for the address) and whether
/// this build updates itself.
#[derive(Debug, Clone, Default)]
pub struct Start {
    pub accounts: AccountsSnapshot,
    pub project: Option<PathBuf>,
    pub prefs: Prefs,
    pub drafts: Drafts,
    pub default_instance: Option<String>,
    pub update: UpdatePolicy,
    pub clock: Clock,
}

/// The wall clock the window reads: the system's, or one pinned instant so
/// a label that reads the time draws the same on every run of the tour.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Clock {
    #[default]
    System,
    Pinned(DateTime<Utc>),
}

impl Clock {
    #[must_use]
    pub fn now(self) -> DateTime<Utc> {
        match self {
            Self::System => Utc::now(),
            Self::Pinned(at) => at,
        }
    }
}
