//! How [`FakeFarm`](super::FakeFarm) reads a result, cancels a run and takes an
//! answer.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt::routines::model::RunId;

use super::error::FarmError;
use super::fake::{FakeAnswerArgs, FakeFarmState, encode, fault};
use super::transport::FarmArguments;
use super::wire::{FarmResultLink, FarmRunPhase, FarmTaskResult, FarmTaskState};

impl FakeFarmState {
    pub(super) fn result(&self, task: &RunId) -> Result<FarmArguments, FarmError> {
        let found = self.find(task)?;
        if found.phase().is_going() {
            return Err(fault("task_not_terminal"));
        }
        encode(&FarmTaskResult {
            result: FarmResultLink {
                url: format!("https://results.farm.invalid/{}", task.as_str()),
            },
            summary: Some(format!("{} finished", task.as_str())),
        })
    }

    pub(super) fn cancel(&mut self, task: &RunId) -> Result<FarmArguments, FarmError> {
        if !self.find(task)?.phase().is_going() {
            return Err(fault("task_not_cancellable"));
        }
        self.touch(task, |found| {
            found.state = FarmTaskState::Cancelled;
            found.question = None;
        });
        Ok(FarmArguments::new())
    }

    pub(super) fn answer(&mut self, args: &FakeAnswerArgs) -> Result<FarmArguments, FarmError> {
        let found = self.find(&args.task_id)?;
        let open = found.phase() == FarmRunPhase::Asking
            && found
                .question
                .as_ref()
                .is_some_and(|asked| asked.seq == args.seq);
        if !open {
            return Err(fault("no_open_question"));
        }
        self.touch(&args.task_id, |found| found.question = None);
        Ok(FarmArguments::new())
    }
}
