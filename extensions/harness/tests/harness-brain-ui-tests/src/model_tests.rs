//! Availability and failures as the shell reduces them, and counted strings.

use systemprompt_harness::client::screen::brain::{Availability, BrainFailure};
use systemprompt_harness::extension::{EnabledExtensions, extension_id};
use systemprompt_harness::members::brain::{BRAIN_EXTENSION, BrainError, BrainStatus};
use systemprompt_harness_views::brain::{reduce, strings};
use systemprompt_models::brain::FactStatus;

#[test]
fn availability_is_withheld_unless_the_instance_enables_the_brain() {
    assert_eq!(
        reduce::availability(None, BrainStatus::Enabled),
        Availability::Withheld
    );
    let other: EnabledExtensions = std::iter::once(extension_id!("drive")).collect();
    assert_eq!(
        reduce::availability(Some(&other), BrainStatus::Enabled),
        Availability::Withheld
    );
    let enabled: EnabledExtensions = std::iter::once(BRAIN_EXTENSION).collect();
    assert_eq!(
        reduce::availability(Some(&enabled), BrainStatus::Detached),
        Availability::Detached
    );
    assert_eq!(
        reduce::availability(Some(&enabled), BrainStatus::Checking),
        Availability::Checking
    );
    assert_eq!(
        reduce::availability(Some(&enabled), BrainStatus::Disabled),
        Availability::Disabled
    );
    assert!(reduce::availability(Some(&enabled), BrainStatus::Enabled).is_ready());
}

#[test]
fn errors_reduce_to_what_the_person_can_act_on() {
    assert_eq!(
        reduce::failure(&BrainError::Disabled),
        BrainFailure::Disabled
    );
    assert_eq!(
        reduce::failure(&BrainError::NoInstance),
        BrainFailure::NoInstance
    );
    let forbidden = BrainError::Forbidden {
        endpoint: "POST /api/v1/brain/facts/{id}/confirm",
        error_key: None,
    };
    assert_eq!(reduce::failure(&forbidden), BrainFailure::Forbidden);
    let invalid = BrainError::InvalidInput { what: "reason" };
    assert_eq!(reduce::failure(&invalid), BrainFailure::Invalid);
    assert!(BrainFailure::Unreachable.is_retryable());
    assert!(!BrainFailure::Forbidden.is_retryable());
}

#[test]
fn counted_strings_read_naturally() {
    assert_eq!(strings::recalled(1), "1 team fact recalled");
    assert_eq!(strings::recalled(3), "3 team facts recalled");
    assert_eq!(strings::open_proposals(2), "Proposals (2)");
    assert!(
        FactStatus::ALL
            .into_iter()
            .all(|status| !strings::status(status).is_empty())
    );
}
