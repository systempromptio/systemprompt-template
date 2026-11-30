//! The extension destinations (Drive, Brain, Governance) as the instance
//! admits them: the discovery offer, overridden by the manifest's extension
//! list for this host once a sync applies one, as core's
//! `destinations_model` reads them. The live app opens none of these pages
//! yet, so an admitted or unstated destination is absent from the sidebar
//! (N13); one the instance states it does not admit is listed disabled with
//! its reason (N11).

use systemprompt_harness::client::screen::destinations::{
    DestinationAdmission, DestinationsModel, ExtensionDestination, NotAdmittedReason,
};
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::rune::Icon;
use systemprompt_ui_views::components::theme::rune_kit::glyphs;
use systemprompt_ui_views::frame::{Destination, admission_reason};
use systemprompt_ui_views::governance::Admission;

const DRIVE: &str = "Drive";
const BRAIN: &str = "Brain";
const GOVERNANCE: &str = "Governance";

/// What the instance has said about the destinations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Admissions {
    pub offer: DestinationsModel,
    pub enabled: Option<Vec<String>>,
}

impl Default for Admissions {
    fn default() -> Self {
        Self {
            offer: DestinationsModel::unstated(),
            enabled: None,
        }
    }
}

impl Admissions {
    // Why: the manifest is newer and per account, so it wins when it states
    // a list; otherwise the discovery offer stands.
    #[must_use]
    pub fn model(&self) -> DestinationsModel {
        let Some(listed) = &self.enabled else {
            return self.offer.clone();
        };
        DestinationsModel::from_fn(|destination| {
            if listed.iter().any(|id| id == destination.extension_id()) {
                DestinationAdmission::Admitted
            } else {
                DestinationAdmission::NotAdmitted(NotAdmittedReason::ExtensionNotAdmitted)
            }
        })
    }
}

/// Whether discovery says the instance serves no harness host at all.
#[must_use]
pub fn withheld(model: &DestinationsModel) -> bool {
    model.entries.iter().any(|entry| {
        entry.admission == DestinationAdmission::NotAdmitted(NotAdmittedReason::HarnessWithheld)
    })
}

fn face(destination: ExtensionDestination) -> (&'static str, &'static Icon) {
    match destination {
        ExtensionDestination::Drive => (DRIVE, &glyphs::FOLDER),
        ExtensionDestination::Brain => (BRAIN, &glyphs::SPARKLE),
        ExtensionDestination::Governance => (GOVERNANCE, &kit_glyphs::SHIELD_CHECK),
    }
}

// Why: both reasons say the same to the person: this instance does not
// offer the destination here.
const fn admission(reason: NotAdmittedReason) -> Admission {
    match reason {
        NotAdmittedReason::HarnessWithheld | NotAdmittedReason::ExtensionNotAdmitted => {
            Admission::NoExtension
        },
    }
}

/// The sidebar's destinations: only those the instance does not admit,
/// each disabled with its reason.
#[must_use]
pub fn sidebar(model: &DestinationsModel) -> Vec<Destination> {
    model
        .entries
        .iter()
        .filter_map(|entry| match entry.admission {
            DestinationAdmission::NotAdmitted(reason) => {
                let (label, icon) = face(entry.destination);
                Some(Destination {
                    id: entry.destination.extension_id().to_owned(),
                    label: label.to_owned(),
                    icon,
                    count: None,
                    selected: false,
                    unavailable: admission_reason(admission(reason)),
                })
            },
            DestinationAdmission::Admitted | DestinationAdmission::Unstated => None,
        })
        .collect()
}
