//! The run viewer and the runs panel joined to the farm.
//!
//! [`RunsDesk`] holds the two views' models and every farm task seen, keyed
//! by run; a press hands it an intent and it answers with [`RunsEffect`]s that
//! [`RunsService`] carries out against the instance's farm client. Live status
//! comes from polling: each [`RunsEffect::Poll`] runs one
//! [`FarmRunWatch::poll`](systemprompt_device_members::routines::farm::FarmRunWatch::poll) and
//! the desk asks for the next one after [`POLL_LIVE`] while a run is live,
//! [`POLL_IDLE`] otherwise. A run's question is answered through the farm's
//! answer call, Stop cancels it, Run again launches its prompt again and a
//! finished run's reply goes out as a continuation.

mod desk;
mod map;
pub mod proposals;
mod proposals_definition;
mod proposals_map;
mod scope;
mod service;

use std::sync::Arc;
use std::time::Duration;

use systemprompt_device_members::routines::farm::{
    FarmError, FarmRunEvent, FarmTask, FarmTranscriptMessage,
};
use systemprompt_routines::model::RunId;
use systemprompt_ui_views::scheduled::runs::RunAction;

pub use desk::RunsDesk;
pub use map::{facts_of, row_of, state_of};
pub use scope::RunsRoutine;
pub use service::RunsService;

// Why: `DynWork` polls the farm every few seconds while a run it shows is
// live, and seldom otherwise.
pub const POLL_LIVE: Duration = Duration::from_secs(4);
pub const POLL_IDLE: Duration = Duration::from_secs(60);

/// What the runs views ask the farm to do.
#[derive(Debug, Clone)]
pub enum RunsEffect {
    Poll,
    Read(RunId),
    Cancel(RunId),
    Rerun(Box<FarmTask>),
    Answer { task: RunId, seq: u64, text: String },
    Reply { parent: Box<FarmTask>, text: String },
    // Why: the next poll, after this long; the host's timer posts `Due`.
    Wake(Duration),
    // Why: the run's cloud chat, by its session ref, opened by the host.
    OpenChat(String),
}

/// One run as read for the viewer: the task, its conversation and summary.
#[derive(Debug, Clone)]
pub struct RunRead {
    pub task: FarmTask,
    pub transcript: Vec<FarmTranscriptMessage>,
    pub summary: Option<String>,
}

/// What came back from the farm.
#[derive(Debug, Clone)]
pub enum RunsEvent {
    Polled(Result<Vec<FarmRunEvent>, Arc<FarmError>>),
    Read(RunId, Result<Box<RunRead>, Arc<FarmError>>),
    // Why: `Ok(Some(run))` names the run a rerun or a reply launched.
    Done {
        task: RunId,
        action: RunAction,
        result: Result<Option<RunId>, Arc<FarmError>>,
    },
    // Why: the press had no farm to go to: no instance is applied yet.
    NotConnected(Option<RunAction>),
    Due,
}
