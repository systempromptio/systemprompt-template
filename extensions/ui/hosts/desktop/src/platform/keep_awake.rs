//! Keeping the computer awake while a run is in flight.
//!
//! The first run to
//! start takes the hold, the last to end lets it go, as `DynWork`'s main does
//! with Electron's `powerSaveBlocker` ("prevent-app-suspension"). Rune has
//! no such call; the hold is the system's own tool, held for as long as its
//! process lives: `caffeinate -i` on macOS, `systemd-inhibit --what=idle:sleep`
//! on Linux. Windows has no hold here yet (docs/ui/UPSTREAM-REQUESTS.md).

use std::collections::BTreeSet;
use std::io;
use std::process::{Child, Command, Stdio};

// Why: what `systemd-inhibit --list` names as holding the lock; read by
// the system's tools, never drawn by a view.
#[cfg(not(target_os = "macos"))]
const WHO: &str = "systemprompt Harness";
#[cfg(not(target_os = "macos"))]
const WHY: &str = "A run is in flight";

/// What the lease asks of the system as runs start and end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AwakeAsk {
    Hold,
    Release,
}

/// The runs in flight, by id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeepAwake {
    runs: BTreeSet<String>,
}

impl KeepAwake {
    pub fn started(&mut self, run: &str) -> Option<AwakeAsk> {
        let first = self.runs.is_empty();
        (self.runs.insert(run.to_owned()) && first).then_some(AwakeAsk::Hold)
    }

    pub fn ended(&mut self, run: &str) -> Option<AwakeAsk> {
        (self.runs.remove(run) && self.runs.is_empty()).then_some(AwakeAsk::Release)
    }

    pub fn clear(&mut self) -> Option<AwakeAsk> {
        let held = !self.runs.is_empty();
        self.runs.clear();
        held.then_some(AwakeAsk::Release)
    }

    #[must_use]
    pub fn held(&self) -> bool {
        !self.runs.is_empty()
    }
}

/// The system's hold, while it lives. Dropping it lets go.
#[derive(Debug, Default)]
pub struct Hold {
    child: Option<Child>,
}

impl Hold {
    pub fn apply(&mut self, ask: AwakeAsk) -> io::Result<()> {
        match ask {
            AwakeAsk::Hold => {
                if self.child.as_mut().is_some_and(exited) {
                    self.child = None;
                }
                if self.child.is_none() {
                    self.child = Some(spawn()?);
                }
                Ok(())
            },
            AwakeAsk::Release => {
                self.release();
                Ok(())
            },
        }
    }

    fn release(&mut self) {
        if let Some(mut child) = self.child.take() {
            drop(child.stdin.take());
            if let Err(error) = child.kill() {
                tracing::debug!(%error, "the keep-awake hold had ended already");
            }
            if let Err(error) = child.wait() {
                tracing::warn!(%error, "the keep-awake hold was not reaped");
            }
        }
    }
}

// Why: a hold whose process has exited (a polkit refusal, no logind, a
// killed caffeinate) holds nothing, so the next hold takes it again.
fn exited(child: &mut Child) -> bool {
    match child.try_wait() {
        Ok(Some(status)) => {
            tracing::warn!(%status, "the keep-awake hold had ended; taking it again");
            true
        },
        Ok(None) => false,
        Err(error) => {
            tracing::warn!(%error, "the keep-awake hold could not be checked");
            false
        },
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        self.release();
    }
}

#[cfg(target_os = "macos")]
fn spawn() -> io::Result<Child> {
    Command::new("caffeinate")
        .args(["-i", "-w", &std::process::id().to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
}

#[cfg(target_os = "linux")]
fn spawn() -> io::Result<Child> {
    Command::new("systemd-inhibit")
        .args([
            "--what=idle:sleep",
            "--mode=block",
            &format!("--who={WHO}"),
            &format!("--why={WHY}"),
            "cat",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
}

#[cfg(target_os = "windows")]
fn spawn() -> io::Result<Child> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        format!("{WHO}: {WHY}, but this build cannot keep Windows awake"),
    ))
}

#[cfg(test)]
#[path = "keep_awake_tests.rs"]
mod tests;
