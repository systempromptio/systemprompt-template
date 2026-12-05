//! The brain's own types reduced to the brain screen's models. The client
//! layer may not name the members layer, so the reductions live here.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt_engine::run::extension::EnabledExtensions;

use crate::client::screen::brain::{Availability, BrainFailure, failure_of_client};
use crate::members::brain::error::BrainError;
use crate::members::brain::extension::BRAIN_EXTENSION;
use crate::members::brain::service::BrainStatus;

#[must_use]
pub fn availability(enabled: Option<&EnabledExtensions>, status: BrainStatus) -> Availability {
    if !enabled.is_some_and(|enabled| enabled.contains(&BRAIN_EXTENSION)) {
        return Availability::Withheld;
    }
    match status {
        BrainStatus::Detached => Availability::Detached,
        BrainStatus::Checking => Availability::Checking,
        BrainStatus::Disabled => Availability::Disabled,
        BrainStatus::Enabled => Availability::Ready,
    }
}

impl From<&BrainError> for BrainFailure {
    fn from(error: &BrainError) -> Self {
        match error {
            BrainError::NoInstance => Self::NoInstance,
            BrainError::Unconfirmed => Self::Unconfirmed,
            BrainError::Disabled => Self::Disabled,
            BrainError::NotFound { .. } => Self::NotFound,
            BrainError::Forbidden { .. } => Self::Forbidden,
            BrainError::Tombstoned { .. } => Self::Tombstoned,
            BrainError::Conflict { .. } => Self::Conflict,
            BrainError::Invalid { .. } | BrainError::InvalidInput { .. } => Self::Invalid,
            BrainError::Client(error) => failure_of_client(error),
        }
    }
}
