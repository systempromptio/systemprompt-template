//! [`RoutinesClock`]: the local clock's tick and the store's sync with the instance.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::time::Duration;

use async_trait::async_trait;
use systemprompt::device::accounts::Accounts;
use systemprompt::harness::extension::{BackgroundService, CancellationToken};
use systemprompt::routines::clock::NAP;
use systemprompt::routines::model::DeviceId;
use systemprompt::routines::store::{POLL_MS, RETRY_MS, SyncDevice};

use super::handle::RoutinesHandle;

/// Ticks the local clock every minute and syncs the store with the applied
/// instance every few minutes.
#[derive(Debug, Clone)]
pub struct RoutinesClock {
    handle: RoutinesHandle,
    accounts: Accounts,
}

impl RoutinesClock {
    pub const fn new(handle: RoutinesHandle, accounts: Accounts) -> Self {
        Self { handle, accounts }
    }

    fn device(&self) -> Option<SyncDevice> {
        let id = DeviceId::try_new(String::from(self.accounts.install_id())).ok()?;
        Some(SyncDevice {
            id,
            name: self.accounts.device_name().to_owned(),
        })
    }

    async fn round(&self, next_sync: i64) -> i64 {
        let now = chrono::Utc::now().timestamp_millis();
        let Some(device) = self.device() else {
            return next_sync;
        };
        if let Err(error) = self.handle.tick(&device.id, now).await {
            tracing::warn!(error = %error, "the routines clock could not tick");
        }
        if now < next_sync || self.handle.target().is_err() {
            return next_sync;
        }
        match self.handle.sync(device, now).await {
            Ok(report) if report.offline => now + RETRY_MS,
            Ok(_) => now + POLL_MS,
            Err(error) => {
                tracing::warn!(error = %error, "the routines sync did not finish");
                now + RETRY_MS
            },
        }
    }
}

#[async_trait]
impl BackgroundService for RoutinesClock {
    fn name(&self) -> &'static str {
        "routines-clock"
    }

    async fn run(&self, cancel: CancellationToken) {
        let nap = Duration::from_millis(NAP.unsigned_abs());
        let mut next_sync = 0;
        loop {
            next_sync = self.round(next_sync).await;
            tokio::select! {
                () = cancel.cancelled() => return,
                () = tokio::time::sleep(nap) => {},
            }
        }
    }
}
