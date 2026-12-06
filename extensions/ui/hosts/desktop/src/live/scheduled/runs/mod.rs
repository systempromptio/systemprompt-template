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
mod proposals_chat;
mod proposals_definition;
mod proposals_map;
mod scope;
mod service;

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chrono::{DateTime, Utc};

use systemprompt_device_members::routines::farm::{
    FarmError, FarmRunEvent, FarmRunEventKind, FarmTask, FarmTranscriptMessage,
};
use systemprompt_routines::model::RunId;
use systemprompt_ui_views::components::feedback::Tone;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::toast::ToastSpec;
use systemprompt_ui_views::scheduled::runs::{
    RunAction, RunEntry, RunNews, RunNotify, entry_run, run_news,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::LiveApp;
use super::super::toasts::ToastSubject;
use super::ScheduledPage;

pub use desk::RunsDesk;
pub use map::{entry_of, facts_of, local_session, row_of, session_of, state_of};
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

// Why: each run the poll saw end, as a notice under the task's option; a
// run already read on another surface is not news.
#[must_use]
pub fn news(
    events: &[FarmRunEvent],
    notify: RunNotify,
    now: DateTime<Utc>,
    locale: Locale,
) -> Vec<RunNews> {
    events
        .iter()
        .filter(|event| event.kind == FarmRunEventKind::Finished)
        .filter(|event| event.task.viewed != Some(true))
        .filter_map(|event| run_news(&row_of(&event.task, now), notify, locale))
        .collect()
}

// Why: entering a task's runs opens its newest unread run; with nothing
// unread the panel is the landing.
#[must_use]
pub fn entry(desk: &RunsDesk) -> Option<RowRef> {
    let routine = desk.routine.as_ref()?;
    let unread: Vec<RunEntry> = desk
        .tasks
        .values()
        .filter(|task| routine.admits(task))
        .map(entry_of)
        .filter(|entry| entry.unread)
        .collect();
    entry_run(&unread, None)
}

fn now_s() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

// Why: a run that ended raises a toast whose Open shows it in the viewer;
// a focused window already on the runs follows it in place instead.
pub(crate) fn tell(app: &mut LiveApp, events: &[FarmRunEvent]) {
    let in_place = crate::platform::window_focused()
        && super::is_open(app)
        && matches!(app.scheduled.page, ScheduledPage::Runs | ScheduledPage::Run);
    if in_place {
        return;
    }
    // Why: core keeps no per-task notification option yet, so every task
    // tells of its failures and finishes, `DynWork`'s default.
    for told in news(events, RunNotify::default(), Utc::now(), app.locale) {
        let tone = if told.failed {
            Tone::Danger
        } else {
            Tone::Success
        };
        let spec = ToastSpec::new(tone, told.title)
            .description(told.description)
            .undo(told.open);
        app.toast_at(spec, Some(ToastSubject::ScheduledRun(told.run)), now_s());
    }
}
