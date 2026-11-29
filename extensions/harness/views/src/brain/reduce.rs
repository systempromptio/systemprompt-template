//! The brain service's own types reduced to core's screen models.
//!
//! Core's client layer may not name the members layer, so until
//! `members::brain` offers them as `From` impls the shell keeps them here.

use systemprompt_harness::client::screen::brain::{
    Availability, BrainFailure, FactFilter, Load, PAGE_SIZE,
};
use systemprompt_harness::extension::EnabledExtensions;
use systemprompt_harness::members::brain::{BRAIN_EXTENSION, BrainError, BrainStatus, FactQuery};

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

pub const fn failure(error: &BrainError) -> BrainFailure {
    match error {
        BrainError::NoInstance => BrainFailure::NoInstance,
        BrainError::Unconfirmed => BrainFailure::Unconfirmed,
        BrainError::Disabled => BrainFailure::Disabled,
        BrainError::NotFound { .. } => BrainFailure::NotFound,
        BrainError::Forbidden { .. } => BrainFailure::Forbidden,
        BrainError::Tombstoned { .. } => BrainFailure::Tombstoned,
        BrainError::Conflict { .. } => BrainFailure::Conflict,
        BrainError::Invalid { .. } | BrainError::InvalidInput { .. } => BrainFailure::Invalid,
        BrainError::Client(error) => BrainFailure::of_client(error),
    }
}

pub fn fact_query(filter: &FactFilter, after: Option<String>) -> FactQuery {
    FactQuery {
        kind: filter.kind.clone(),
        subject: filter.subject.clone(),
        statuses: filter.statuses.clone(),
        limit: Some(PAGE_SIZE),
        after,
        ..FactQuery::default()
    }
}

// Why: core settles a read without logging, so the error is logged here, where
// it is reduced.
pub(crate) fn settle<T>(result: Result<T, BrainError>, what: &'static str) -> Load<T> {
    Load::settle(result.map_err(|error| {
        tracing::warn!(what, error = %error, "a brain read failed");
        failure(&error)
    }))
}
