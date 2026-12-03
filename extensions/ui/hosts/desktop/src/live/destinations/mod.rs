//! The extension destinations (Drive, Brain, Governance) as the instance admits
//! them:
//!
//! the discovery offer, overridden by the manifest's extension list for this
//! host once a sync applies one, as core's `destinations_model` reads them.
//!
//! One the instance states it does not admit is listed here disabled with its
//! reason (N11); one it admits is listed by its own module ([`drive`],
//! [`brain`], [`governance`]), each drawn in the working pane, and an unstated
//! one is absent (N13). Notifications, which the manifest alone admits, is in
//! [`notifications`]. A press on a destination the instance does not offer
//! raises a toast with its reason ([`refuse`]).

pub mod brain;
pub mod brain_actions;
mod brain_edit;
pub mod brain_filter;
pub mod brain_form;
mod brain_graph;
pub mod brain_intents;
mod brain_model;
mod brain_palette;
mod brain_parts;
pub mod brain_review;
pub mod brain_rows;
mod brain_run;
mod brain_slots;
mod brain_views;
mod brain_views_rows;
mod brain_wire;
pub mod drive;
pub mod drive_folder;
pub mod drive_intents;
pub mod drive_levels;
pub mod drive_model;
pub mod drive_preview;
pub mod drive_run;
pub mod drive_threads;
pub mod governance;
pub mod governance_intents;
pub mod governance_list;
mod governance_port;
mod governance_read;
pub mod notice_intents;
mod notice_port;
pub mod notice_rows;
pub mod notifications;

use std::time::{SystemTime, UNIX_EPOCH};

use systemprompt_harness::client::screen::destinations::{
    DestinationAdmission, DestinationsModel, ExtensionDestination, NotAdmittedReason,
};
use systemprompt_ui_views::brain::brain_bindings;
use systemprompt_ui_views::business::{members_bindings_in, messages_bindings_in};
use systemprompt_ui_views::components::feedback::Tone;
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Icon, KeyEvent};
use systemprompt_ui_views::components::theme::rune_kit::glyphs;
use systemprompt_ui_views::components::toast::ToastSpec;
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::frame::{Destination, admission_reason_in, page_key as table_key};
use systemprompt_ui_views::governance::governance_bindings;
use systemprompt_ui_views::notifications::{NOT_STATED, closed_in, notification_bindings};

use super::LiveApp;

const DRIVE: &str = "Drive";
const BRAIN: &str = "Brain";
const GOVERNANCE: &str = "Governance";

/// What the instance has said about the destinations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Admissions {
    pub offer: DestinationsModel,
    pub enabled: Option<Vec<String>>,
    // Why: how many discoveries in a row have stated nothing; the next
    // waits longer, and none is asked past PROBE_LIMIT.
    pub probes: u32,
}

pub const PROBE_LIMIT: u32 = 6;

impl Default for Admissions {
    fn default() -> Self {
        Self {
            offer: DestinationsModel::unstated(),
            enabled: None,
            probes: 0,
        }
    }
}

// Why: a discovery that stated nothing (a slow or failed probe) is asked
// again after a growing wait, so one failure does not hide the destinations
// for the session; a stated offer stops it.
pub(super) fn follow_discovery(app: &mut LiveApp) {
    if app.admissions.offer != DestinationsModel::unstated() {
        app.admissions.probes = 0;
        return;
    }
    if app.admissions.probes >= PROBE_LIMIT {
        return;
    }
    let Some(account) = app.accounts.active_account() else {
        return;
    };
    app.admissions.probes += 1;
    let address = account.url.clone();
    app.push(super::Effect::DiscoverAgain(address, app.admissions.probes));
}

// Why: a sync that lands is a sign the instance answers again, so an
// unstated offer is asked for at once and its retries start over.
pub(super) fn discover_on_sync(app: &mut LiveApp) {
    if app.admissions.offer != DestinationsModel::unstated() {
        return;
    }
    if let Some(account) = app.accounts.active_account() {
        let address = account.url.clone();
        app.admissions.probes = 0;
        app.push(super::Effect::Discover(address));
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
pub fn sidebar(model: &DestinationsModel, locale: Locale) -> Vec<Destination> {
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
                    unavailable: admission_reason_in(entry.admission, locale),
                })
            },
            DestinationAdmission::Admitted | DestinationAdmission::Unstated => None,
        })
        .collect()
}

// Why: the shown destination's own keys, from the table Settings >
// Shortcuts lists for it, so a key listed there acts while the working
// pane shows it.
pub fn page_key(app: &mut LiveApp, ev: &KeyEvent) -> bool {
    if brain::is_open(app) {
        table_key(app, ev, &brain_bindings(), brain::intent)
    } else if drive::is_open(app) {
        super::drive::ui::page_key(app, ev)
    } else if governance::is_open(app) {
        table_key(app, ev, &governance_bindings(), governance::intent)
    } else if super::knowledge::is_open(app) {
        super::knowledge::page_key(app, ev)
    } else if super::scheduled::is_open(app) {
        super::scheduled::page_key(app, ev)
    } else if notifications::is_open(app) {
        table_key(app, ev, &notification_bindings(), notifications::intent)
    } else if super::work::shows(app, DestinationView::Messages) {
        table_key(
            app,
            ev,
            &messages_bindings_in(app.locale),
            super::members::messages::intent,
        )
    } else if super::work::shows(app, DestinationView::Members) {
        table_key(
            app,
            ev,
            &members_bindings_in(app.locale),
            super::members::people::intent,
        )
    } else {
        false
    }
}

fn admission_of(app: &LiveApp, destination: ExtensionDestination) -> DestinationAdmission {
    app.admissions
        .model()
        .entries
        .iter()
        .find(|e| e.destination == destination)
        .map_or(DestinationAdmission::Unstated, |e| e.admission)
}

// Why: why a press on a destination opens nothing: the instance does not
// admit it, has not said, or (the Brain) has turned it off. A Brain still
// attaching opens, and its page says where it stands.
#[must_use]
pub fn refusal(app: &LiveApp, view: DestinationView) -> Option<String> {
    let admission = match view {
        DestinationView::Inbox => notifications::admission(app),
        DestinationView::Drive => admission_of(app, ExtensionDestination::Drive),
        DestinationView::Brain => admission_of(app, ExtensionDestination::Brain),
        DestinationView::Governance => admission_of(app, ExtensionDestination::Governance),
        DestinationView::Messages | DestinationView::Members => super::members::admission(app),
    };
    match admission {
        DestinationAdmission::Unstated => Some(NOT_STATED.to_owned()),
        DestinationAdmission::NotAdmitted(_) => admission_reason_in(admission, app.locale),
        // Why: an admitted Brain the instance reports off still opens: its
        // page names the setting and who can change it.
        DestinationAdmission::Admitted => None,
    }
}

fn now_s() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

// Why: a press on a destination the instance does not offer, from the
// sidebar, a header tab, the palette or a chord, says why in a toast
// instead of being dropped; true when it was refused.
pub fn refuse(app: &mut LiveApp, view: DestinationView) -> bool {
    let Some(why) = refusal(app, view) else {
        return false;
    };
    let spec = ToastSpec::new(
        Tone::Warning,
        closed_in(app.locale, view.name_in(app.locale)),
    )
    .description(why);
    app.toast_at(spec, None, now_s());
    true
}

// Why: the header's Inbox tab and the sidebar draw the same figure, the
// one the inbox itself calls unread; none while it is not admitted.
#[must_use]
pub fn unread_count(app: &LiveApp) -> usize {
    if !notifications::admitted(app) {
        return 0;
    }
    usize::try_from(app.notifications.unread()).unwrap_or(usize::MAX)
}
