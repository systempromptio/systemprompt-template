//! The last refusal of a stored credential that the sync reported.
//!
//! The sync's status shows a refusal only until it stops that account's loop
//! and goes idle, which can be before any window reads it. This watcher is
//! subscribed as the sync starts and keeps the refusal, so the sign-in gate
//! can say why it opened. It forgets it when any account signs in or an
//! account signs out without a refusal following, so a stale reason never
//! shows.

use std::collections::BTreeSet;
use std::sync::Arc;

use systemprompt_device::accounts::{Accounts, AccountsSnapshot};
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_device::view::{AccountStatus, SyncErrorKind, SyncStatus};
use systemprompt_harness::sync::SyncEngine;
use systemprompt_traits::BackgroundTasks;
use tokio::sync::watch;

const TASK: &str = "sync-refusals";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RefusalLatch {
    kept: Option<SyncStatus>,
    signed_in: BTreeSet<AccountId>,
}

impl RefusalLatch {
    pub fn on_accounts(&mut self, snapshot: &AccountsSnapshot) {
        let now: BTreeSet<AccountId> = snapshot
            .accounts
            .iter()
            .filter(|account| account.status == AccountStatus::SignedIn)
            .map(|account| account.id.clone())
            .collect();
        let signed_in_one = now.difference(&self.signed_in).next().is_some();
        let signed_out_one = self.signed_in.difference(&now).next().is_some();
        if signed_in_one || signed_out_one {
            self.kept = None;
        }
        self.signed_in = now;
    }

    pub fn on_status(&mut self, status: &SyncStatus) {
        if matches!(
            status,
            SyncStatus::Error {
                kind: SyncErrorKind::Refused,
                ..
            }
        ) {
            self.kept = Some(status.clone());
        }
    }

    pub const fn kept(&self) -> Option<&SyncStatus> {
        self.kept.as_ref()
    }
}

#[derive(Debug)]
pub(crate) struct Refusals {
    latest: watch::Sender<Option<SyncStatus>>,
}

impl Refusals {
    pub(crate) fn watch(
        sync: &SyncEngine,
        accounts: &Accounts,
        tasks: &BackgroundTasks,
    ) -> Arc<Self> {
        let refusals = Arc::new(Self {
            latest: watch::Sender::new(None),
        });
        let mut statuses = sync.subscribe();
        let mut snapshots = accounts.subscribe();
        let keeper = Arc::clone(&refusals);
        tasks.spawn_cancellable(TASK, move |cancel| async move {
            let mut latch = RefusalLatch::default();
            latch.on_accounts(&snapshots.borrow_and_update());
            latch.on_status(&statuses.borrow_and_update());
            loop {
                keeper.latest.send_replace(latch.kept().cloned());
                // Why: a refusal signs out before the sync reports it; read sign-outs first.
                tokio::select! {
                    biased;
                    () = cancel.cancelled() => return,
                    changed = snapshots.changed() => {
                        if changed.is_err() {
                            return;
                        }
                        latch.on_accounts(&snapshots.borrow_and_update());
                    },
                    changed = statuses.changed() => {
                        if changed.is_err() {
                            return;
                        }
                        latch.on_status(&statuses.borrow_and_update());
                    },
                }
            }
        });
        refusals
    }

    pub(crate) fn subscribe(&self) -> watch::Receiver<Option<SyncStatus>> {
        self.latest.subscribe()
    }
}
