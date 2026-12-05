//! A local run answered or stopped from the shell: the reply goes to the
//! session's open question, a stop aborts the session and ends the run.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt::routines::clock::{DueRun, start_now};
use systemprompt::routines::model::{RoutineConversation, RoutineId, RunId};
use systemprompt::routines::store::{RunEnd, ask_run, end_run};

use super::handle::{RoutinesHandle, RoutinesHandleError};

impl RoutinesHandle {
    // Why: "Run now" on a local routine: a manual run the runner begins at
    // once, outside the clock's occurrences.
    pub async fn run_now(
        &self,
        routine: &RoutineId,
        now: i64,
    ) -> Result<DueRun, RoutinesHandleError> {
        self.engine()?;
        let due = self.update(|store| start_now(store, routine, now)).await?;
        self.announce(&due);
        Ok(due)
    }

    pub async fn answer_run(&self, run: &RunId, text: &str) -> Result<(), RoutinesHandleError> {
        let engine = self.engine()?;
        let asked = self
            .routines()
            .await
            .runs
            .into_iter()
            .find(|stored| &stored.id == run)
            .and_then(|stored| stored.question)
            .ok_or(RoutinesHandleError::NoQuestion)?;
        if !engine.answer(asked.id.as_str(), text) {
            return Err(RoutinesHandleError::NoQuestion);
        }
        self.update(|store| ask_run(store, run, None)).await
    }

    pub async fn cancel_run(&self, run: &RunId, now: i64) -> Result<(), RoutinesHandleError> {
        let engine = self.engine()?;
        let session = self
            .routines()
            .await
            .runs
            .into_iter()
            .find(|stored| &stored.id == run)
            .and_then(|stored| stored.conversation);
        if let Some(RoutineConversation::Session { session, .. }) = session {
            // Why: discard-ok: a session already idle has nothing to stop; the run ends
            // here either way.
            let _stopped = engine.stop(&session);
        }
        self.update(|store| end_run(store, run, RunEnd::Cancelled, now))
            .await
    }
}
