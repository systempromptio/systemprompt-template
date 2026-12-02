//! A named thread the host owns: started with a stop signal, then stopped and
//! joined when its owner drops it, so no thread outlives shutdown.

use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

/// The signal an owned thread's body watches; [`StopSignal::wait`] is also
/// its sleep.
#[derive(Debug, Clone, Default)]
pub struct StopSignal(Arc<(Mutex<bool>, Condvar)>);

impl StopSignal {
    fn raise(&self) {
        let (stopped, changed) = &*self.0;
        *stopped.lock().unwrap_or_else(PoisonError::into_inner) = true;
        changed.notify_all();
    }

    pub fn wait(&self, timeout: Duration) -> bool {
        let (stopped, changed) = &*self.0;
        let guard = stopped.lock().unwrap_or_else(PoisonError::into_inner);
        let (guard, _) = changed
            .wait_timeout_while(guard, timeout, |stopped| !*stopped)
            .unwrap_or_else(PoisonError::into_inner);
        *guard
    }
}

/// A thread whose stop signal is raised, and which is joined, when this
/// drops.
#[derive(Debug)]
pub struct OwnedThread {
    stop: StopSignal,
    handle: Option<JoinHandle<()>>,
}

impl OwnedThread {
    pub fn spawn(
        name: &str,
        body: impl FnOnce(&StopSignal) + Send + 'static,
    ) -> std::io::Result<Self> {
        let stop = StopSignal::default();
        let signal = stop.clone();
        let handle = std::thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || body(&signal))?;
        Ok(Self {
            stop,
            handle: Some(handle),
        })
    }
}

impl Drop for OwnedThread {
    fn drop(&mut self) {
        self.stop.raise();
        let Some(handle) = self.handle.take() else {
            return;
        };
        let name = handle.thread().name().unwrap_or_default().to_owned();
        if handle.join().is_err() {
            tracing::warn!(thread = %name, "an owned thread panicked");
        }
    }
}
