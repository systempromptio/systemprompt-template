//! [`Tasks`]: the runtime tasks a live join spawns and owns.
//!
//! Each runs on the library's runtime; finished tasks are pruned on each
//! spawn, and dropping the set or calling [`Tasks::abort_all`] aborts the
//! rest.

use std::sync::{Mutex, PoisonError};

use systemprompt_mobile::MobileError;
use systemprompt_traits::OwnedTask;

#[derive(Debug, Default)]
pub(crate) struct Tasks(Mutex<Vec<OwnedTask<()>>>);

impl Tasks {
    pub(crate) fn spawn<F>(&self, name: &'static str, task: F) -> Result<(), MobileError>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let runtime = systemprompt_mobile::runtime::runtime()?;
        let _entered = runtime.enter();
        let mut tasks = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        tasks.retain(|task| !task.is_finished());
        tasks.push(OwnedTask::spawn(name, task));
        drop(tasks);
        Ok(())
    }

    pub(crate) fn abort_all(&self) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }
}
