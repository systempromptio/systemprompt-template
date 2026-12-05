//! [`ExecError`]: why a run place refused a run or a call on it.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt_models::sessions::ModeUnavailable;
use systemprompt_routines::farm::FarmError;

use super::exec_remote::RemoteCallError;
use super::execution::RunPlace;
use super::handle::RoutinesHandleError;
use super::run_engine::RunStartError;

/// Why a place refused a run or a call on it.
#[derive(Debug, thiserror::Error)]
pub enum ExecError {
    #[error("no engine runs this device's sessions yet")]
    NoEngine,
    #[error("no applied instance reaches this place")]
    Withheld,
    #[error("the instance does not offer remote sessions: {reason:?}")]
    ModeUnavailable { reason: ModeUnavailable },
    #[error("the run was asked for one place and named another")]
    WrongPlace,
    #[error("a remote session needs a valid agent name")]
    NoAgent,
    #[error("a {place:?} run cannot be resumed")]
    NoResume { place: RunPlace },
    #[error("the run has no such open question")]
    NoQuestion,
    #[error(transparent)]
    Start(#[from] RunStartError),
    #[error(transparent)]
    Farm(#[from] FarmError),
    #[error(transparent)]
    Remote(#[from] RemoteCallError),
}

impl From<RoutinesHandleError> for ExecError {
    fn from(error: RoutinesHandleError) -> Self {
        match error {
            RoutinesHandleError::NoEngine => Self::NoEngine,
            _ => Self::Withheld,
        }
    }
}
