//! The extension destinations (Drive, Brain, Governance) as the instance
//! admits them: the discovery offer, overridden by the manifest's extension
//! list for this host once a sync applies one, as core's
//! `destinations_model` reads them. One the instance states it does not
//! admit is listed here disabled with its reason (N11); one it admits is
//! listed by its own page ([`drive`], [`brain`], [`governance`]), and an
//! unstated one is absent (N13). Notifications, which the manifest alone
//! admits, is in [`notifications`].

pub mod brain;
pub mod brain_intents;
pub mod brain_rows;
pub mod drive;
pub mod drive_folder;
pub mod drive_intents;
pub mod drive_model;
pub mod drive_preview;
pub mod drive_run;
pub mod drive_threads;
pub mod governance;
pub mod governance_intents;
pub mod governance_line;
pub mod notice_intents;
pub mod notice_rows;
pub mod notifications;

use systemprompt_harness::client::screen::destinations::{
    DestinationAdmission, DestinationsModel, ExtensionDestination, NotAdmittedReason,
};
use systemprompt_ui_views::brain::brain_bindings;
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::rune::{Icon, Key, KeyEvent};
use systemprompt_ui_views::components::theme::rune_kit::glyphs;
use systemprompt_ui_views::drive::drive_bindings;
use systemprompt_ui_views::frame::{Destination, admission_reason, page_key as table_key};
use systemprompt_ui_views::governance::governance_bindings;
use systemprompt_ui_views::notifications::notification_bindings;

use super::LiveApp;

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

// Why: The sidebar's destinations: only those the instance does not admit,
// each disabled with its reason.
#[must_use]
pub fn sidebar(model: &DestinationsModel) -> Vec<Destination> {
    model
        .entries
        .iter()
        .filter_map(|entry| match entry.admission {
            DestinationAdmission::NotAdmitted(_) => {
                let (label, icon) = face(entry.destination);
                Some(Destination {
                    id: entry.destination.extension_id().to_owned(),
                    label: label.to_owned(),
                    icon,
                    count: None,
                    selected: false,
                    unavailable: admission_reason(entry.admission),
                })
            },
            DestinationAdmission::Admitted | DestinationAdmission::Unstated => None,
        })
        .collect()
}

// Why: the open page's own keys, from the table Settings > Shortcuts lists
// for it, so a key listed there acts while its page is open.
pub fn page_key(app: &mut LiveApp, ev: &KeyEvent) -> bool {
    if matches!(ev.key, Key::Escape) && app.leave_destination() {
        true
    } else if brain::is_open(app) {
        table_key(app, ev, &brain_bindings(), brain::intent)
    } else if drive::is_open(app) {
        table_key(app, ev, &drive_bindings(), drive::intent)
    } else if governance::is_open(app) {
        table_key(app, ev, &governance_bindings(), governance::intent)
    } else if notifications::is_open(app) {
        table_key(app, ev, &notification_bindings(), notifications::intent)
    } else {
        false
    }
}
