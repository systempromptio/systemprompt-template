//! [`TaskSet`]: the background tasks a member spawns and owns. Finished tasks
//! are pruned on each spawn; dropping the set or calling
//! [`TaskSet::abort_all`] aborts the rest.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::sync::{Mutex, PoisonError};

use systemprompt::traits::OwnedTask;

#[derive(Debug, Default)]
pub(crate) struct TaskSet(Mutex<Vec<OwnedTask<()>>>);

impl TaskSet {
    pub(crate) fn spawn<F>(&self, name: &'static str, task: F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let mut tasks = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        tasks.retain(|task| !task.is_finished());
        tasks.push(OwnedTask::spawn(name, task));
    }

    pub(crate) fn abort_all(&self) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }
}
