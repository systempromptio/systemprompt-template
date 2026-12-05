//! The background services the members contributed to the assembled
//! composition, each run as an owned task only while
//! the instance's enablement admits its extension:
//!
//! started when it is admitted, cancelled when the enablement withdraws it,
//! started again when it is admitted again.
//!
//! One that ends on its own waits for the enablement to change, so a service
//! that cannot run does not spin.

use std::sync::Arc;

use systemprompt_harness::contract::{BackgroundServices, Dependencies, SpExtensions};
use systemprompt_harness::extension::{
    BackgroundService, Contributed, EnabledExtensions, ExtensionId, SpContext,
};
use systemprompt_traits::{BackgroundTasks, CancellationToken};
use tokio::sync::watch;

type EnablementFeed = watch::Receiver<Option<EnabledExtensions>>;

struct Admitted {
    extension: ExtensionId,
    service: Arc<dyn BackgroundService>,
    extensions: SpExtensions,
}

enum Stopped {
    Withdrawn,
    Ended,
    Cancelled,
}

pub fn spawn_all(
    tasks: &BackgroundTasks,
    extensions: &SpExtensions,
    resolved: &Dependencies,
    ctx: &SpContext,
) {
    let Some(services) = resolved.find::<Arc<BackgroundServices>>() else {
        return;
    };
    for Contributed { extension, item } in services.iter() {
        let name = item.name();
        let admitted = Admitted {
            extension: extension.clone(),
            service: Arc::clone(item),
            extensions: extensions.clone(),
        };
        let enablement = ctx.enablement.subscribe();
        tasks.spawn_cancellable(name, move |cancel| admitted.run(enablement, cancel));
    }
}

impl Admitted {
    async fn run(self, mut enablement: EnablementFeed, cancel: CancellationToken) {
        let service = self.service.name();
        loop {
            if !self.wait_for_admission(&mut enablement, &cancel).await {
                return;
            }
            tracing::info!(extension = %self.extension, service, "extension service started");
            match self.run_admitted(&mut enablement, &cancel).await {
                Stopped::Cancelled => return,
                Stopped::Withdrawn => {
                    tracing::info!(extension = %self.extension, service, "extension service stopped; the extension is withheld");
                },
                Stopped::Ended => {
                    tracing::warn!(extension = %self.extension, service, "extension service ended on its own");
                    if !next_change(&mut enablement, &cancel).await {
                        return;
                    }
                },
            }
        }
    }

    // Why: the resolved extensions decide, so one whose dependency is
    // withheld is withheld too.
    fn admits(&self, enabled: Option<&EnabledExtensions>) -> bool {
        self.extensions
            .admitted(enabled)
            .iter()
            .any(|entry| entry.metadata.id == self.extension)
    }

    async fn wait_for_admission(
        &self,
        enablement: &mut EnablementFeed,
        cancel: &CancellationToken,
    ) -> bool {
        loop {
            if self.admits(enablement.borrow_and_update().as_ref()) {
                return true;
            }
            if !next_change(enablement, cancel).await {
                return false;
            }
        }
    }

    async fn run_admitted(
        &self,
        enablement: &mut EnablementFeed,
        cancel: &CancellationToken,
    ) -> Stopped {
        let stop = cancel.child_token();
        let mut run = self.service.run(stop.clone());
        loop {
            tokio::select! {
                () = &mut run => return stopped(cancel, Stopped::Ended),
                changed = enablement.changed() => {
                    let admitted =
                        changed.is_ok() && self.admits(enablement.borrow_and_update().as_ref());
                    if !admitted {
                        stop.cancel();
                        run.await;
                        return stopped(cancel, Stopped::Withdrawn);
                    }
                },
            }
        }
    }
}

fn stopped(cancel: &CancellationToken, otherwise: Stopped) -> Stopped {
    if cancel.is_cancelled() {
        Stopped::Cancelled
    } else {
        otherwise
    }
}

async fn next_change(enablement: &mut EnablementFeed, cancel: &CancellationToken) -> bool {
    tokio::select! {
        () = cancel.cancelled() => false,
        changed = enablement.changed() => changed.is_ok(),
    }
}
