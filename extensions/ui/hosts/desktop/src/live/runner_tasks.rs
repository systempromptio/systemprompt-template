//! The window's background work: every task the window starts is owned by
//! one set on the [`ServiceLink`], and the set is stopped before the
//! services are, so nothing the window spawned outlives it.
//!
//! One-shot work (a read, a write, an answer) is drained for a short while
//! and aborted after; a loop that follows a feed, and a wait that only wakes
//! the window, stops as soon as the window does.

use std::future::Future;
use std::time::Duration;

use systemprompt_traits::{DrainOutcome, OwnedTask};

use super::runner::ServiceLink;

const WINDOW_DRAIN: Duration = Duration::from_secs(2);

impl ServiceLink {
    pub(super) fn spawn_task(
        &self,
        name: &'static str,
        job: impl Future<Output = ()> + Send + 'static,
    ) {
        let _entered = self.runtime.enter();
        self.tasks.spawn(name, job);
    }

    pub(super) fn follow_task(
        &self,
        name: &'static str,
        job: impl Future<Output = ()> + Send + 'static,
    ) {
        let _entered = self.runtime.enter();
        self.tasks.spawn_cancellable(name, move |stop| async move {
            if stop.run_until_cancelled(job).await.is_none() {
                tracing::debug!(task = name, "a window task stopped with the window");
            }
        });
    }

    pub(super) fn blocking_task(&self, name: &'static str, work: impl FnOnce() + Send + 'static) {
        let _entered = self.runtime.enter();
        self.tasks.spawn_blocking(name, work);
    }

    pub(super) fn owned_task(
        &self,
        name: &'static str,
        job: impl Future<Output = ()> + Send + 'static,
    ) -> OwnedTask<()> {
        let _entered = self.runtime.enter();
        OwnedTask::spawn(name, job)
    }

    pub(super) async fn stop_tasks(&self) {
        if let DrainOutcome::TimedOut { in_flight } =
            self.tasks.shutdown_or_abort(WINDOW_DRAIN).await
        {
            tracing::warn!(
                in_flight,
                "window tasks outlived the drain and were aborted"
            );
        }
    }
}
