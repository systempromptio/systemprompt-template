//! The headless picture of every page: the live window's own reducer and
//! view over a reading made by hand, with no server.
//!
//! Each page is reached as the live tour's scenes reach theirs (the reading
//! replayed, then the part only the services would deliver fed through the
//! reducer), so the picture is the page the window draws: its frame, its
//! sidebar and title bar, and the page in the centre or the working pane.
//! `tour::pages` registers one state per page for `harness-tour --state`.

mod brain;
mod brain_desk;
mod brain_tabs;
mod layers;
mod places;
mod reading;
mod sections;
mod settings;
mod signin;
#[cfg(test)]
mod tests;

use systemprompt_harness::client::screen::brain::Availability;
use systemprompt_harness::members::brain::{BrainFeed, BrainStatus};
use systemprompt_ui_desktop::live::destinations::brain::{BrainEvent, admitted};
use systemprompt_ui_desktop::live::{Event, LiveApp, Start};

use super::{Observed, SceneError, settled};

pub use reading::observed;

/// One page: its state id and how it is reached from the reading.
#[derive(Debug, Clone, Copy)]
pub struct Picture {
    pub id: &'static str,
    pub build: fn(&Observed) -> Result<LiveApp, SceneError>,
}

// Why: a seed cannot fail, so a page that could not be reached draws the
// first-run gate, which no page state shows; the tests hold every page
// to its own state.
fn seed(build: fn(&Observed) -> Result<LiveApp, SceneError>) -> LiveApp {
    observed()
        .and_then(|o| build(&o))
        .map_or_else(
            |_unreached| settled(LiveApp::new(Start::default())),
            brain_on,
        )
}

// Why: the reading admits the Brain but no service reports its feed, so
// every page drew the Brain row as not connected; the pictures show an
// instance whose Brain is switched on, as the Brain pages already do.
fn brain_on(mut app: LiveApp) -> LiveApp {
    if admitted(&app) && app.brain.availability(true) != Availability::Ready {
        let feed = BrainFeed {
            status: BrainStatus::Enabled,
            ..BrainFeed::default()
        };
        app.on(Event::Brain(BrainEvent::Feed(feed)));
    }
    settled(app)
}

macro_rules! pictures {
    ($($seed:ident => $id:literal, $build:path;)*) => {
        $(
            #[must_use]
            pub fn $seed() -> LiveApp {
                seed($build)
            }
        )*

        /// Every page in registry order.
        pub const PICTURES: &[Picture] = &[$(Picture { id: $id, build: $build },)*];
    };
}

pictures! {
    settings_account => "page-settings-account", settings::account;
    settings_models => "page-settings-models", settings::models;
    settings_agents => "page-settings-agents", settings::agents;
    settings_servers => "page-settings-servers", settings::servers;
    settings_permissions => "page-settings-permissions", settings::permissions;
    settings_new_rule => "page-settings-new-rule", settings::new_rule;
    settings_appearance => "page-settings-appearance", settings::appearance;
    settings_notifications => "page-settings-notifications", settings::notifications;
    settings_shortcuts => "page-settings-shortcuts", settings::shortcuts;
    settings_updates => "page-settings-updates", settings::updates;
    settings_about => "page-settings-about", settings::about;
    home_empty => "page-home-empty", sections::home_empty;
    home_sessions => "page-home-sessions", sections::home_sessions;
    brain_facts => "page-brain-facts", brain::brain_facts;
    brain_fact => "page-brain-fact", brain::brain_fact;
    brain_proposals => "page-brain-proposals", brain::brain_proposals;
    brain_pane => "page-brain-pane", sections::brain_pane;
    governance_list => "page-governance-list", sections::governance_list;
    governance_open => "page-governance-open", sections::governance_open;
    governance_empty => "page-governance-empty", sections::governance_empty;
    governance_pane => "page-governance-pane", sections::governance_pane;
    inbox_unread => "page-inbox-unread", sections::inbox_unread;
    inbox_read => "page-inbox-read", sections::inbox_read;
    inbox_empty => "page-inbox-empty", sections::inbox_empty;
    inbox_pane => "page-inbox-pane", sections::inbox_pane;
    scheduled_list => "page-scheduled-list", places::scheduled_list;
    scheduled_detail => "page-scheduled-detail", places::scheduled_detail;
    scheduled_form => "page-scheduled-form", places::scheduled_form;
    knowledge => "page-knowledge", places::knowledge;
    remote_pairing => "page-remote-pairing", places::remote_pairing;
    accounts => "page-accounts", places::accounts;
    signin_welcome => "page-signin-welcome", signin::welcome;
    signin_instance => "page-signin-instance", signin::instance;
    signin_browser => "page-signin-browser", signin::browser;
    signin_success => "page-signin-success", signin::success;
    signin_finalizing => "page-signin-finalizing", signin::finalizing;
    brain_overview => "page-brain-overview", brain_tabs::brain_overview;
    brain_graph => "page-brain-graph", brain_tabs::brain_graph;
    brain_activity => "page-brain-activity", brain_tabs::brain_activity;
    brain_recall => "page-brain-recall", brain_tabs::brain_recall;
    brain_review => "page-brain-review", brain_desk::brain_review;
    brain_edit => "page-brain-edit", brain_desk::brain_edit;
    palette_open => "page-palette-open", layers::palette_open;
    row_menu => "page-row-menu", layers::row_menu;
    delete_dialog => "page-delete-dialog", layers::delete_dialog;
    notice_toast => "page-notice-toast", layers::notice_toast;
    pane_empty => "page-pane-empty", layers::pane_empty;
}
