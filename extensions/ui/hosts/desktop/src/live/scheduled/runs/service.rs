//! The farm calls behind the runs views.

use std::sync::Arc;

use chrono::{DateTime, Utc};
use systemprompt_device_members::routines::farm::{
    FarmClient, FarmError, FarmLaunch, FarmRunWatch, FarmTask,
};
use systemprompt_routines::model::RunId;
use systemprompt_ui_views::scheduled::runs::RunAction;
use tokio::sync::Mutex;

use super::{RunRead, RunsEffect, RunsEvent};

/// The farm client and the watch every poll goes through. Cheap to clone.
#[derive(Debug, Clone)]
pub struct RunsService {
    farm: FarmClient,
    watch: Arc<Mutex<FarmRunWatch>>,
}

fn rerun_of(task: &FarmTask) -> FarmLaunch {
    FarmLaunch {
        prompt: task.prompt.clone(),
        agent_id: task.agent_id.clone(),
        origin_context: task.origin_context.clone(),
        ..FarmLaunch::default()
    }
}

impl RunsService {
    #[must_use]
    pub fn new(farm: FarmClient, since: DateTime<Utc>) -> Self {
        Self {
            farm,
            watch: Arc::new(Mutex::new(FarmRunWatch::new(since))),
        }
    }

    async fn read(&self, id: &RunId) -> Result<RunRead, FarmError> {
        let mut task = self.farm.task(id).await?;
        // Why: a finished run opened in the viewer has been read.
        if !task.phase().is_going()
            && task.viewed == Some(false)
            && self.farm.mark_viewed(id).await.is_ok()
        {
            task.viewed = Some(true);
        }
        let transcript = self.farm.transcript(id, None).await?.messages;
        let summary = if task.phase().is_going() {
            None
        } else {
            self.farm
                .result(id)
                .await
                .ok()
                .and_then(|found| found.summary)
        };
        Ok(RunRead {
            task,
            transcript,
            summary,
        })
    }

    // Why: `None` for an effect the host carries itself (a timer, a chat).
    pub async fn carry(&self, effect: RunsEffect) -> Option<RunsEvent> {
        let done = |task: RunId, action, result: Result<Option<RunId>, FarmError>| {
            Some(RunsEvent::Done {
                task,
                action,
                result: result.map_err(Arc::new),
            })
        };
        match effect {
            RunsEffect::Poll => {
                let polled = self.watch.lock().await.poll(&self.farm).await;
                Some(RunsEvent::Polled(polled.map_err(Arc::new)))
            },
            RunsEffect::Read(id) => {
                let read = self.read(&id).await.map(Box::new).map_err(Arc::new);
                Some(RunsEvent::Read(id, read))
            },
            RunsEffect::Cancel(id) => {
                let result = self.farm.cancel(&id).await.map(|()| None);
                done(id, RunAction::Cancel, result)
            },
            RunsEffect::Rerun(task) => {
                let result = self.farm.launch(&rerun_of(&task)).await;
                done(
                    task.task_id,
                    RunAction::Rerun,
                    result.map(|l| Some(l.task_id)),
                )
            },
            RunsEffect::Answer { task, seq, text } => {
                let result = self.farm.answer(&task, seq, &text).await.map(|()| None);
                done(task, RunAction::Answer, result)
            },
            RunsEffect::Reply { parent, text } => {
                let result = self.farm.reply(&parent, &text).await;
                done(
                    parent.task_id,
                    RunAction::Reply,
                    result.map(|l| Some(l.task_id)),
                )
            },
            RunsEffect::Wake(_) | RunsEffect::OpenChat(_) => None,
        }
    }
}
