//! The relay connection as a background service: while remote control is on,
//! an instance is applied and the host is attached, one socket to the
//! instance's relay, redialled with backoff.
//!
//! A close for the relay's lifetime or its shutdown redials at once. A
//! failure three times running shows as an error: `offline` when the socket
//! did not open, `refused` when the instance said no; each try after a
//! refusal asks for a fresh token. Turning remote control off or moving to
//! another instance closes every phone's session first.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use systemprompt::remote_protocol::socket::RelayClose;
use systemprompt::traits::CancellationToken;

use super::error::RemoteDeskError;
use super::handle::RemoteDeskHandle;
use super::shared::DeskShared;
use super::tunnel::{TunnelParts, close_all, run_tunnel};
use super::view::{DeskFailure, DeskStatus};
use systemprompt::harness::extension::BackgroundService;

const RETRY_MIN: Duration = Duration::from_secs(1);
const RETRY_MAX: Duration = Duration::from_secs(30);
const FAILURES_SHOWN: u32 = 3;

/// Keeps the desktop's relay socket open while remote control is on.
#[derive(Debug, Clone)]
pub struct RemoteDeskService {
    handle: RemoteDeskHandle,
}

impl RemoteDeskService {
    pub const fn new(handle: RemoteDeskHandle) -> Self {
        Self { handle }
    }
}

fn backoff(failures: u32) -> Duration {
    let doubled = RETRY_MIN.saturating_mul(2u32.saturating_pow(failures.saturating_sub(1).min(5)));
    doubled.min(RETRY_MAX)
}

const fn failure_of(error: &RemoteDeskError) -> DeskFailure {
    match error {
        RemoteDeskError::Relay { .. } | RemoteDeskError::Credentials => DeskFailure::Refused,
        RemoteDeskError::Insecure(_) => DeskFailure::Insecure,
        _ => DeskFailure::Offline,
    }
}

async fn connected_once(
    shared: &Arc<DeskShared>,
    cancel: &CancellationToken,
) -> Result<Option<u16>, RemoteDeskError> {
    let Some((relay, attached)) = shared.ready() else {
        return Ok(None);
    };
    shared.set_status(DeskStatus::Connecting, None);
    let socket = relay.dial(attached.key.public.peer_id()).await?;
    shared.set_status(DeskStatus::Connected, None);
    let parts = TunnelParts {
        shared: Arc::clone(shared),
        ops: attached.ops,
        key: attached.key,
        protocol: attached.protocol,
        account: relay.account().clone(),
    };
    let mut config = shared.config.subscribe();
    config.mark_unchanged();
    let stop = cancel.child_token();
    let tunnel = run_tunnel(parts, socket, stop.clone());
    tokio::pin!(tunnel);
    tokio::select! {
        code = &mut tunnel => Ok(code),
        _ = config.changed() => {
            close_all(shared);
            stop.cancel();
            Ok(tunnel.await)
        },
        () = cancel.cancelled() => {
            close_all(shared);
            stop.cancel();
            Ok(tunnel.await)
        },
    }
}

#[async_trait]
impl BackgroundService for RemoteDeskService {
    fn name(&self) -> &'static str {
        "remote control"
    }

    async fn run(&self, cancel: CancellationToken) {
        let shared = Arc::clone(&self.handle.shared);
        let mut config = shared.config.subscribe();
        let mut failures: u32 = 0;
        while !cancel.is_cancelled() {
            config.mark_unchanged();
            if shared.ready().is_none() {
                let enabled = shared
                    .ledger
                    .get()
                    .is_some_and(super::ledger::PhoneLedger::enabled);
                let status = if enabled {
                    DeskStatus::Idle
                } else {
                    DeskStatus::Off
                };
                shared.set_status(status, None);
                failures = 0;
                tokio::select! {
                    () = cancel.cancelled() => return,
                    _ = config.changed() => continue,
                }
            }
            match connected_once(&shared, &cancel).await {
                Ok(Some(code)) if RelayClose::from_code(code).redial_now() => {
                    failures = 0;
                    continue;
                },
                Ok(_) => failures = 1,
                Err(error) => {
                    tracing::info!(%error, "the relay socket did not open");
                    failures = failures.saturating_add(1);
                    if failures >= FAILURES_SHOWN {
                        shared.set_status(DeskStatus::Error, Some(failure_of(&error)));
                    }
                },
            }
            tokio::select! {
                () = cancel.cancelled() => return,
                _ = config.changed() => {},
                () = tokio::time::sleep(backoff(failures)) => {},
            }
        }
    }
}
