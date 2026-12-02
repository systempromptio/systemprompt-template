//! A first sync that does not land.
//!
//! After sign-in the window waits a bounded time for the instance to be applied
//! to governance (a sync that ends `Synced`). When the bound passes first, the
//! sync line says the instance has not answered, with Retry (which asks for the
//! sync again and waits again) and the instance's address in the account line
//! it opens; the model picker says the same instead of an empty list. A sync
//! that lands later takes the words away, and a key awaiting review is never
//! read as an instance that has not answered. The bound is kept on the
//! runtime's timer, so the reducer only hears that a given round's time is up.

use std::time::Duration;

use chrono::{DateTime, Utc};
use systemprompt_device::view::SyncStatus;
use systemprompt_harness::client::screen::governance::{SyncFailure, SyncLine, ago};

use super::{Effect, LiveApp};

pub const BOUND: Duration = Duration::from_secs(20);

/// The wait for the first applied sync: the round a timer belongs to, when
/// it began, and whether its bound has passed with nothing applied.
#[derive(Debug, Clone, Default, Copy)]
pub struct SyncWait {
    round: u64,
    since: Option<DateTime<Utc>>,
    overdue: bool,
}

impl SyncWait {
    #[must_use]
    pub const fn overdue(&self) -> bool {
        self.overdue
    }

    #[must_use]
    pub const fn round(&self) -> u64 {
        self.round
    }
}

#[must_use]
pub fn unanswered_words(address: &str) -> String {
    format!("The instance at {address} has not answered, so it has sent no models yet.")
}

impl LiveApp {
    #[must_use]
    pub const fn sync_applied(&self) -> bool {
        matches!(self.sync, Some(SyncStatus::Synced { .. }))
    }

    pub(super) fn begin_sync_wait(&mut self) {
        self.sync_wait.overdue = false;
        if self.sync_applied() {
            self.sync_wait.since = None;
            return;
        }
        self.sync_wait.round += 1;
        self.sync_wait.since = Some(Utc::now());
        self.push(Effect::SyncWait(self.sync_wait.round));
    }

    // Why: Retry asks for the sync again and, while nothing is applied,
    // waits the bound again before saying so.
    pub(super) fn retry_sync(&mut self) {
        self.push(Effect::SyncNow);
        if !self.sync_applied() {
            self.begin_sync_wait();
        }
    }

    pub(super) fn sync_wait_elapsed(&mut self, round: u64) {
        if round == self.sync_wait.round
            && self.live
            && !self.sync_applied()
            && !self.key_awaits_review()
        {
            self.sync_wait.overdue = true;
        }
    }

    pub(super) const fn sync_heard(&mut self, status: &SyncStatus) {
        if matches!(status, SyncStatus::Synced { .. }) {
            self.sync_wait.overdue = false;
            self.sync_wait.since = None;
            self.sync_wait.round += 1;
        }
    }

    // Why: a sync that never answered reads as unreachable, whose fix is
    // Retry; a line that already says more (a failure, a sync landed, signed
    // out) is left as it is, and a key awaiting review is not unreachable.
    #[must_use]
    pub fn unanswered(&self, line: SyncLine) -> SyncLine {
        let overdue = self.sync_wait.overdue && !self.key_awaits_review();
        let Some(since) = self.sync_wait.since.filter(|_| overdue) else {
            return line;
        };
        match line {
            SyncLine::NoSync | SyncLine::Waiting | SyncLine::Syncing => SyncLine::Failed {
                kind: SyncFailure::Unreachable,
                ago: ago(since, Utc::now()),
            },
            other => other,
        }
    }

    #[must_use]
    pub fn unanswered_cause(&self) -> Option<String> {
        if !self.sync_wait.overdue || self.sync_applied() || self.key_awaits_review() {
            return None;
        }
        let address = self.accounts.active_account().map(|a| a.url.clone())?;
        Some(unanswered_words(&address))
    }
}
