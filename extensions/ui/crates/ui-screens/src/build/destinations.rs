//! The extension destinations' admission.
//!
//! The admission comes from what the instance states: the
//! signed manifest's `host_extensions` entry for the harness when a synced
//! manifest carries one, else the discovery document's `harness` offer. The
//! model itself is `systemprompt_screens::destinations`.
//!
//! `destinations_model` takes the manifest's extension list for the harness
//! (`None` when no manifest is synced or it has no entry for the harness) and
//! the discovery document's `harness` section. The manifest is newer and per
//! account, so it wins when it states anything.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt_models::bridge::ids::HostExtensionId;
use systemprompt_models::bridge::instance::{ExtensionAdmission, HostOffer};
pub use systemprompt_screens::destinations::{
    DestinationAdmission, DestinationEntry, DestinationsModel, ExtensionDestination,
    NotAdmittedReason,
};

#[must_use]
pub fn destinations_model(
    offer: Option<&HostOffer>,
    manifest: Option<&[HostExtensionId]>,
) -> DestinationsModel {
    DestinationsModel::from_fn(|destination| {
        let id = destination.extension_id();
        if let Some(listed) = manifest {
            return if listed.iter().any(|extension| extension.as_str() == id) {
                DestinationAdmission::Admitted
            } else {
                DestinationAdmission::NotAdmitted(NotAdmittedReason::ExtensionNotAdmitted)
            };
        }
        match offer {
            None => DestinationAdmission::Unstated,
            Some(HostOffer::Withheld) => {
                DestinationAdmission::NotAdmitted(NotAdmittedReason::HostWithheld)
            },
            Some(served) => admission_of(served.admission(id)),
        }
    })
}

#[must_use]
pub const fn admission_of(admission: ExtensionAdmission) -> DestinationAdmission {
    match admission {
        ExtensionAdmission::Admitted => DestinationAdmission::Admitted,
        ExtensionAdmission::NotAdmitted => {
            DestinationAdmission::NotAdmitted(NotAdmittedReason::ExtensionNotAdmitted)
        },
        ExtensionAdmission::Unstated => DestinationAdmission::Unstated,
    }
}
