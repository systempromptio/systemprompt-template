//! The desktop's relay lines over one socket: the router under its lock, a
//! wakeup per line, and the socket's sender.
//!
//! Sending is synchronous, so a sealed frame enters the socket's queue in the
//! order its session sealed it.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use systemprompt::remote_protocol::desktop::{
    DesktopLines, DesktopRouter, LineId, LineTake, Routed,
};
use systemprompt::remote_protocol::error::{RemoteError, RemoteResult};
use tokio::sync::{Notify, mpsc};

#[derive(Debug)]
pub(super) struct TunnelLines {
    router: Mutex<DesktopRouter>,
    wakes: Mutex<HashMap<LineId, Arc<Notify>>>,
    outbound: mpsc::UnboundedSender<Vec<u8>>,
}

impl TunnelLines {
    pub(super) fn new(router: DesktopRouter, outbound: mpsc::UnboundedSender<Vec<u8>>) -> Self {
        Self {
            router: Mutex::new(router),
            wakes: Mutex::new(HashMap::new()),
            outbound,
        }
    }

    fn wake_of(&self, line: LineId) -> Arc<Notify> {
        let mut wakes = self.wakes.lock().unwrap_or_else(PoisonError::into_inner);
        Arc::clone(wakes.entry(line).or_default())
    }

    pub(super) fn wake(&self, lines: &[LineId]) {
        for line in lines {
            self.wake_of(*line).notify_one();
        }
    }

    pub(super) fn forget(&self, line: LineId) {
        self.wakes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&line);
    }

    pub(super) fn with_router<T>(&self, look: impl FnOnce(&mut DesktopRouter) -> T) -> T {
        look(&mut self.router.lock().unwrap_or_else(PoisonError::into_inner))
    }

    pub(super) fn route(&self, bytes: &[u8]) -> Routed {
        let routed = self.with_router(|router| router.route(bytes));
        if let Routed::Opened { line, .. } | Routed::Queued { line } | Routed::Overflowed { line } =
            &routed
        {
            self.wake(&[*line]);
        }
        routed
    }

    pub(super) fn send_now(&self, bytes: Vec<u8>) -> RemoteResult<()> {
        self.outbound
            // Why: discard-ok: a send fails only once the socket's pump is gone, which is the close
            // named here.
            .send(bytes)
            .map_err(|_closed| RemoteError::closed("relay:1006"))
    }

    pub(super) fn send_sealed(&self, line: LineId, sealed: Vec<Vec<u8>>) -> RemoteResult<()> {
        for ciphertext in sealed {
            let bytes = self
                .with_router(|router| router.seal(line, ciphertext))
                .ok_or_else(|| RemoteError::closed("gone"))?;
            self.send_now(bytes)?;
        }
        Ok(())
    }

    pub(super) async fn next_message(&self, line: LineId) -> RemoteResult<Vec<u8>> {
        loop {
            match self.take(line) {
                LineTake::Message(ciphertext) => return Ok(ciphertext),
                LineTake::Failed(error) => return Err(error),
                LineTake::Empty => self.changed(line).await,
            }
        }
    }
}

impl DesktopLines for TunnelLines {
    fn take(&self, line: LineId) -> LineTake {
        let taken = self.with_router(|router| router.take(line));
        self.wake(&taken.woken);
        taken.take
    }

    fn reject(&self, line: LineId) {
        let woken = self.with_router(|router| router.reject(line));
        self.wake(&woken);
    }

    fn seal(&self, line: LineId, ciphertext: Vec<u8>) -> Option<Vec<u8>> {
        self.with_router(|router| router.seal(line, ciphertext))
    }

    async fn changed(&self, line: LineId) {
        let wake = self.wake_of(line);
        wake.notified().await;
    }

    fn send(&self, bytes: Vec<u8>) -> impl Future<Output = RemoteResult<()>> + Send {
        std::future::ready(self.send_now(bytes))
    }
}
