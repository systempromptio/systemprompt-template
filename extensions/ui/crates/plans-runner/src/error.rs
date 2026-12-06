//! Why a plans call was refused, as a code the views say in words.

use systemprompt_device_members::routines::ExecError;

use crate::store::PlanError;

#[derive(Debug, thiserror::Error)]
pub enum PlansError {
    #[error("no engine runs this device's sessions yet")]
    NoEngine,
    #[error("the place is withheld")]
    Withheld,
    #[error("the instance does not offer this place")]
    ModeUnavailable,
    #[error("the plan is not active")]
    NotActivated,
    #[error("the runner is not running")]
    Closed,
    #[error(transparent)]
    Store(#[from] PlanError),
    #[error("the executor refused: {0}")]
    Executor(String),
}

impl PlansError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::NoEngine => crate::reason::code::NO_ENGINE,
            Self::Withheld => crate::reason::code::WITHHELD,
            Self::ModeUnavailable => crate::reason::code::MODE_UNAVAILABLE,
            Self::NotActivated => crate::reason::code::NOT_ACTIVATED,
            Self::Closed => crate::reason::code::CLOSED,
            Self::Store(_) => crate::reason::code::STORE,
            Self::Executor(_) => crate::reason::code::START_FAILED,
        }
    }

    pub fn of(error: &ExecError) -> Self {
        match error {
            ExecError::NoEngine => Self::NoEngine,
            ExecError::Withheld => Self::Withheld,
            ExecError::ModeUnavailable { .. } => Self::ModeUnavailable,
            other => Self::Executor(other.to_string()),
        }
    }
}
