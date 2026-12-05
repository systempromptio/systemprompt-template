//! The extension destinations' admission: the synced manifest's list wins,
//! else the discovery offer, else nothing is stated.

use systemprompt_harness::client::screen::destinations::{
    DestinationAdmission, DestinationsModel, ExtensionDestination, NotAdmittedReason,
    destinations_model,
};
use systemprompt_models::bridge::ids::HostExtensionId;
use systemprompt_models::bridge::instance::HostOffer;

fn ids(names: &[&str]) -> Vec<HostExtensionId> {
    names
        .iter()
        .map(|name| HostExtensionId::try_new(*name).expect("kebab-case id"))
        .collect()
}

fn admissions(model: &DestinationsModel) -> Vec<(ExtensionDestination, DestinationAdmission)> {
    model
        .entries
        .iter()
        .map(|entry| (entry.destination, entry.admission))
        .collect()
}

const NOT_ADMITTED: DestinationAdmission =
    DestinationAdmission::NotAdmitted(NotAdmittedReason::ExtensionNotAdmitted);

#[test]
fn an_instance_that_says_nothing_leaves_every_destination_unstated() {
    let model = destinations_model(None, None);
    assert_eq!(model, DestinationsModel::unstated());
    assert!(model.entries.iter().all(|entry| entry.admission.opens()));
    assert_eq!(
        model
            .entries
            .iter()
            .map(|entry| entry.destination)
            .collect::<Vec<_>>(),
        ExtensionDestination::ALL
    );
}

#[test]
fn a_served_offer_admits_what_it_lists_and_disables_the_rest() {
    let offer = HostOffer::Served {
        admitted_extensions: ids(&["drive", "governance"]),
    };
    let model = destinations_model(Some(&offer), None);
    assert_eq!(
        admissions(&model),
        [
            (ExtensionDestination::Drive, DestinationAdmission::Admitted),
            (ExtensionDestination::Brain, NOT_ADMITTED),
            (
                ExtensionDestination::Governance,
                DestinationAdmission::Admitted
            ),
        ]
    );
    assert!(!model.admission(ExtensionDestination::Brain).opens());
}

#[test]
fn a_withheld_harness_disables_every_destination_with_its_reason() {
    let model = destinations_model(Some(&HostOffer::Withheld), None);
    for entry in &model.entries {
        assert_eq!(
            entry.admission,
            DestinationAdmission::NotAdmitted(NotAdmittedReason::HostWithheld)
        );
    }
}

#[test]
fn the_manifest_list_wins_over_the_discovery_offer() {
    let offer = HostOffer::Served {
        admitted_extensions: ids(&["drive", "brain", "governance"]),
    };
    let listed = ids(&["brain"]);
    let model = destinations_model(Some(&offer), Some(listed.as_slice()));
    assert_eq!(
        admissions(&model),
        [
            (ExtensionDestination::Drive, NOT_ADMITTED),
            (ExtensionDestination::Brain, DestinationAdmission::Admitted),
            (ExtensionDestination::Governance, NOT_ADMITTED),
        ]
    );

    let empty = destinations_model(None, Some(&[][..]));
    assert!(
        empty
            .entries
            .iter()
            .all(|entry| entry.admission == NOT_ADMITTED),
        "an empty manifest entry says the instance admits none"
    );
}
