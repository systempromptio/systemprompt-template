//! The brain's own types reduced to the brain screen's models.

use systemprompt::device::client::ClientError;
use systemprompt::harness::extension::{EnabledExtensions, ExtensionId};
use systemprompt::harness_client::screen::brain::{
    Availability, BrainFailure, FactFilter, PAGE_SIZE,
};
use systemprompt::models::brain::FactStatus;
use systemprompt_device_members::brain::{
    BRAIN_EXTENSION, BrainError, BrainStatus, FactQuery, availability,
};

fn enabled(ids: &[ExtensionId]) -> EnabledExtensions {
    ids.iter().cloned().collect()
}

#[test]
fn the_brain_is_withheld_until_the_instance_enables_it() {
    let others = enabled(&[ExtensionId::try_new("drive").unwrap()]);
    for status in [
        BrainStatus::Detached,
        BrainStatus::Checking,
        BrainStatus::Enabled,
        BrainStatus::Disabled,
    ] {
        assert_eq!(availability(None, status), Availability::Withheld);
        assert_eq!(availability(Some(&others), status), Availability::Withheld);
    }
}

#[test]
fn an_enabled_brain_follows_the_service_status() {
    let brain = enabled(&[BRAIN_EXTENSION]);
    let cases = [
        (BrainStatus::Detached, Availability::Detached),
        (BrainStatus::Checking, Availability::Checking),
        (BrainStatus::Disabled, Availability::Disabled),
        (BrainStatus::Enabled, Availability::Ready),
    ];
    for (status, expected) in cases {
        assert_eq!(availability(Some(&brain), status), expected);
    }
}

#[test]
fn each_brain_error_reduces_to_what_the_person_can_act_on() {
    let endpoint = "GET /api/v1/brain/facts";
    let cases = [
        (BrainError::NoInstance, BrainFailure::NoInstance),
        (BrainError::Unconfirmed, BrainFailure::Unconfirmed),
        (BrainError::Disabled, BrainFailure::Disabled),
        (
            BrainError::NotFound {
                endpoint,
                error_key: None,
            },
            BrainFailure::NotFound,
        ),
        (
            BrainError::Forbidden {
                endpoint,
                error_key: None,
            },
            BrainFailure::Forbidden,
        ),
        (
            BrainError::Tombstoned { endpoint },
            BrainFailure::Tombstoned,
        ),
        (
            BrainError::Conflict {
                endpoint,
                error_key: None,
            },
            BrainFailure::Conflict,
        ),
        (
            BrainError::Invalid {
                endpoint,
                error_key: None,
            },
            BrainFailure::Invalid,
        ),
        (
            BrainError::InvalidInput {
                what: "an empty subject",
            },
            BrainFailure::Invalid,
        ),
        (
            BrainError::Client(ClientError::Unauthorized {
                endpoint,
                error_key: None,
            }),
            BrainFailure::SignedOut,
        ),
    ];
    for (error, failure) in cases {
        assert_eq!(BrainFailure::from(&error), failure, "{error}");
    }
}

#[test]
fn a_filter_becomes_one_page_of_the_fact_query() {
    let filter = FactFilter {
        kind: FactFilter::parse_kind("decision").unwrap(),
        subject: None,
        statuses: vec![FactStatus::ALL[0]],
    };
    let query = filter.page(Some("cursor-1".to_owned()));
    assert_eq!(query.kind, filter.kind);
    assert_eq!(query.subject, None);
    assert_eq!(query.statuses, filter.statuses);
    assert_eq!(query.limit, Some(PAGE_SIZE));
    assert_eq!(query.after.as_deref(), Some("cursor-1"));
    assert_eq!(query.project, None);
    assert_eq!(query.as_of, None);
}

#[test]
fn an_empty_filter_asks_for_the_first_page_of_everything() {
    let query = FactFilter::default().page(None);
    assert_eq!(
        query,
        FactQuery {
            limit: Some(PAGE_SIZE),
            ..FactQuery::default()
        }
    );
}
