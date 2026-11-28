//! The last refusal of a stored credential that the sync reported.
//!
//! The sync's status shows a refusal only until it stops that account's loop
//! and goes idle, which can be before any window reads it. This watcher is
//! subscribed as the sync starts and keeps the refusal, so the sign-in gate
//! can say why it opened.

use std::sync::Arc;

use systemprompt_device::view::{SyncErrorKind, SyncStatus};
use systemprompt_harness::sync::SyncEngine;
use systemprompt_traits::BackgroundTasks;
use tokio::sync::watch;

const TASK: &str = "sync-refusals";

#[derive(Debug)]
pub(crate) struct Refusals {
    latest: watch::Sender<Option<SyncStatus>>,
}

impl Refusals {
    pub(crate) fn watch(sync: &SyncEngine, tasks: &BackgroundTasks) -> Arc<Self> {
        let refusals = Arc::new(Self {
            latest: watch::Sender::new(None),
        });
        let mut statuses = sync.subscribe();
        let keeper = Arc::clone(&refusals);
        tasks.spawn_cancellable(TASK, move |cancel| async move {
            loop {
                let status = statuses.borrow_and_update().clone();
                if is_refusal(&status) {
                    keeper.latest.send_replace(Some(status));
                }
                tokio::select! {
                    () = cancel.cancelled() => return,
                    changed = statuses.changed() => {
                        if changed.is_err() {
                            return;
                        }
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

const fn is_refusal(status: &SyncStatus) -> bool {
    matches!(
        status,
        SyncStatus::Error {
            kind: SyncErrorKind::Refused,
            ..
        }
    )
}
