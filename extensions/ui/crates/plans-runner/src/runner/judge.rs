//! The judge of an `ai` check as a run: a local session that sees only the
//! judge's prompt, followed until it ends, its last text the verdict.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use systemprompt_device_members::routines::{ExecStart, ExecUpdate, RunExecutor, RunPlace};
use tokio::sync::broadcast::error::RecvError;

use crate::verify::{Judge, JudgeError};

const JUDGE_WAIT: Duration = Duration::from_secs(300);

pub(crate) struct ExecJudge {
    pub(crate) executor: Option<Arc<dyn RunExecutor>>,
    pub(crate) directory: PathBuf,
    pub(crate) title: String,
}

#[async_trait]
impl Judge for ExecJudge {
    async fn generate(&self, prompt: String) -> Result<String, JudgeError> {
        let executor = self.executor.clone().ok_or(JudgeError::NoEngine)?;
        let mut updates = executor.updates();
        let run = executor
            .start(ExecStart {
                place: RunPlace::Local,
                directory: self.directory.clone(),
                text: prompt,
                agent: None,
                model: None,
                title: self.title.clone(),
                origin: None,
                resume: None,
            })
            .await?;
        let wait = async {
            loop {
                match updates.recv().await {
                    Ok(ExecUpdate::Ended {
                        run: ended,
                        text,
                        failure,
                        ..
                    }) if ended == run => {
                        return text.ok_or_else(|| JudgeError::Failed {
                            message: failure.map_or_else(String::new, |failure| failure.message),
                        });
                    },
                    Ok(_) | Err(RecvError::Lagged(_)) => {},
                    Err(RecvError::Closed) => return Err(JudgeError::Closed),
                }
            }
        };
        tokio::time::timeout(JUDGE_WAIT, wait)
            .await
            .map_err(JudgeError::TimedOut)?
    }
}
