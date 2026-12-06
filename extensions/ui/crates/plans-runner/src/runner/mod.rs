//! [`PlansRunner`]: the background service that drives each running plan's
//! phases one at a time through core's `RunExecutor`.
//!
//! It resumes the runs `runs.json` names when the app starts and kills a check
//! a previous run left behind; its work ends with the service.

mod brief;
mod commands;
mod drive;
mod effects;
mod judge;
mod runs;
mod work;

use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use systemprompt_harness::extension::BackgroundService;
use systemprompt_device_members::routines::ExecUpdate;
use systemprompt_traits::CancellationToken;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;

pub use brief::{REVISE, model_of, phase_brief};
pub use drive::next_phase;
pub use runs::{RUNS_FILE, RunEntry, RunsFile, RunsStore, load as load_runs};

use crate::handle::PlansHandle;
use drive::Drive;

pub const SERVICE: &str = "plans-runner";

#[derive(Debug, Clone)]
pub struct PlansRunner {
    handle: PlansHandle,
    state: PathBuf,
    plans: PathBuf,
}

impl PlansRunner {
    pub const fn new(handle: PlansHandle, state: PathBuf, plans: PathBuf) -> Self {
        Self {
            handle,
            state,
            plans,
        }
    }
}

async fn next_update(updates: &mut Option<broadcast::Receiver<ExecUpdate>>) -> ExecUpdate {
    let Some(receiver) = updates.as_mut() else {
        return std::future::pending().await;
    };
    loop {
        match receiver.recv().await {
            Ok(update) => return update,
            Err(RecvError::Lagged(_)) => {},
            Err(RecvError::Closed) => {
                *updates = None;
                return std::future::pending().await;
            },
        }
    }
}

#[async_trait]
impl BackgroundService for PlansRunner {
    fn name(&self) -> &'static str {
        SERVICE
    }

    async fn run(&self, cancel: CancellationToken) {
        let Some(mut commands) = self.handle.take_commands() else {
            return;
        };
        self.handle.attach_state(self.state.clone());
        let runs = Arc::new(RunsStore::open(&self.state));
        let mut drive = Drive::new(self.handle.clone(), self.plans.clone(), runs);
        let mut updates = self.handle.executor().map(|executor| executor.updates());
        drive.resume();
        loop {
            tokio::select! {
                () = cancel.cancelled() => break,
                Some(command) = commands.recv() => drive.command(command),
                update = next_update(&mut updates) => drive.update(update),
                Some(done) = drive.work.join_next() => match done {
                    Ok(work) => drive.finished(work),
                    Err(error) => tracing::warn!(%error, "a plans runner task ended early"),
                },
            }
        }
        drive.work.abort_all();
        for group in drive.runs.clear_checks() {
            crate::verify::kill_group(group);
        }
    }
}
