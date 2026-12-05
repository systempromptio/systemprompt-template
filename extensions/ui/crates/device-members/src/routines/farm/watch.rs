//! [`FarmRunWatch`]: successive task listings turned into run events.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::collections::HashMap;

use chrono::{DateTime, Duration, Utc};
use systemprompt::routines::model::RunId;

use super::client::{FarmClient, TaskListQuery};
use super::error::FarmError;
use super::wire::{FarmRunPhase, FarmTask};

const LOOKBACK_SECONDS: i64 = 30;
const PAGE: u32 = 100;
const PAGES: usize = 5;

/// What happened to a run since the last poll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FarmRunEventKind {
    Started,
    Changed,
    Asked,
    Finished,
}

/// One run that changed, with the task as the farm now reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct FarmRunEvent {
    pub kind: FarmRunEventKind,
    pub task: FarmTask,
}

/// Remembers what each run looked like, so a poll reports only what changed.
#[derive(Debug, Clone)]
pub struct FarmRunWatch {
    since: DateTime<Utc>,
    seen: HashMap<RunId, (DateTime<Utc>, FarmTask)>,
}

impl FarmRunWatch {
    pub fn new(since: DateTime<Utc>) -> Self {
        Self {
            since,
            seen: HashMap::new(),
        }
    }

    pub async fn poll(&mut self, client: &FarmClient) -> Result<Vec<FarmRunEvent>, FarmError> {
        let lookback = Duration::seconds(LOOKBACK_SECONDS);
        let mut query = TaskListQuery {
            updated_since: Some(self.since - lookback),
            limit: Some(PAGE),
            cursor: None,
        };
        let mut events = Vec::new();
        for _ in 0..PAGES {
            let page = client.list_tasks(&query).await?;
            events.extend(page.items.into_iter().filter_map(|task| self.observe(task)));
            match page.next_cursor {
                Some(cursor) => query.cursor = Some(cursor),
                None => break,
            }
        }
        let horizon = self.since - lookback * 2;
        self.seen.retain(|_, (at, _)| *at >= horizon);
        Ok(events)
    }

    pub fn observe(&mut self, task: FarmTask) -> Option<FarmRunEvent> {
        let at = task.updated_at.unwrap_or(self.since);
        let previous = self.seen.get(&task.task_id).map(|(_, seen)| seen);
        if previous == Some(&task) {
            return None;
        }
        let kind = kind_of(previous.map(FarmTask::phase), task.phase());
        self.since = self.since.max(at);
        self.seen.insert(task.task_id.clone(), (at, task.clone()));
        Some(FarmRunEvent { kind, task })
    }
}

const fn kind_of(before: Option<FarmRunPhase>, now: FarmRunPhase) -> FarmRunEventKind {
    match (before, now) {
        (_, FarmRunPhase::Asking) => FarmRunEventKind::Asked,
        (_, FarmRunPhase::Succeeded | FarmRunPhase::Failed | FarmRunPhase::Cancelled) => {
            FarmRunEventKind::Finished
        },
        (None, _) => FarmRunEventKind::Started,
        (Some(_), _) => FarmRunEventKind::Changed,
    }
}
