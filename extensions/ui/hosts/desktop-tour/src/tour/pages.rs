//! The page group's scripts: a seed from `live::pictures`, the live
//! window's view at its first size, and no steps.

use systemprompt_ui_desktop::live::prefs::FIRST_SIZE;
use systemprompt_ui_desktop::live::{LiveApp, view};
use systemprompt_ui_tour::Script;

use super::{Scheme, Screen, TourState};
use crate::live::pictures;

const fn at(seed: fn() -> LiveApp) -> Script<LiveApp> {
    Script {
        seed,
        view: view::view,
        regular: FIRST_SIZE,
        steps: &[],
    }
}

pub(super) const PAGE: TourState = TourState {
    id: "",
    row: None,
    group: "pages",
    screen: "",
    title: "",
    subject: "main",
    purpose: "",
    schemes: &[Scheme::Light, Scheme::Dark],
    script: Screen::Live(&SETTINGS_ACCOUNT),
};

pub(super) const SETTINGS_ACCOUNT: Script<LiveApp> = at(pictures::settings_account);
pub(super) const SETTINGS_MODELS: Script<LiveApp> = at(pictures::settings_models);
pub(super) const SETTINGS_AGENTS: Script<LiveApp> = at(pictures::settings_agents);
pub(super) const SETTINGS_SERVERS: Script<LiveApp> = at(pictures::settings_servers);
pub(super) const SETTINGS_PERMISSIONS: Script<LiveApp> = at(pictures::settings_permissions);
pub(super) const SETTINGS_NEW_RULE: Script<LiveApp> = at(pictures::settings_new_rule);
pub(super) const SETTINGS_APPEARANCE: Script<LiveApp> = at(pictures::settings_appearance);
pub(super) const SETTINGS_NOTIFICATIONS: Script<LiveApp> = at(pictures::settings_notifications);
pub(super) const SETTINGS_SHORTCUTS: Script<LiveApp> = at(pictures::settings_shortcuts);
pub(super) const SETTINGS_UPDATES: Script<LiveApp> = at(pictures::settings_updates);
pub(super) const SETTINGS_ABOUT: Script<LiveApp> = at(pictures::settings_about);
pub(super) const HOME_EMPTY: Script<LiveApp> = at(pictures::home_empty);
pub(super) const HOME_SESSIONS: Script<LiveApp> = at(pictures::home_sessions);
pub(super) const BRAIN_FACTS: Script<LiveApp> = at(pictures::brain_facts);
pub(super) const BRAIN_FACT: Script<LiveApp> = at(pictures::brain_fact);
pub(super) const BRAIN_PROPOSALS: Script<LiveApp> = at(pictures::brain_proposals);
pub(super) const BRAIN_PANE: Script<LiveApp> = at(pictures::brain_pane);
pub(super) const GOVERNANCE_LIST: Script<LiveApp> = at(pictures::governance_list);
pub(super) const GOVERNANCE_OPEN: Script<LiveApp> = at(pictures::governance_open);
pub(super) const GOVERNANCE_EMPTY: Script<LiveApp> = at(pictures::governance_empty);
pub(super) const GOVERNANCE_PANE: Script<LiveApp> = at(pictures::governance_pane);
pub(super) const INBOX_UNREAD: Script<LiveApp> = at(pictures::inbox_unread);
pub(super) const INBOX_READ: Script<LiveApp> = at(pictures::inbox_read);
pub(super) const INBOX_EMPTY: Script<LiveApp> = at(pictures::inbox_empty);
pub(super) const INBOX_PANE: Script<LiveApp> = at(pictures::inbox_pane);
pub(super) const SCHEDULED_LIST: Script<LiveApp> = at(pictures::scheduled_list);
pub(super) const SCHEDULED_DETAIL: Script<LiveApp> = at(pictures::scheduled_detail);
pub(super) const SCHEDULED_FORM: Script<LiveApp> = at(pictures::scheduled_form);
pub(super) const KNOWLEDGE: Script<LiveApp> = at(pictures::knowledge);
pub(super) const REMOTE_PAIRING: Script<LiveApp> = at(pictures::remote_pairing);
pub(super) const ACCOUNTS: Script<LiveApp> = at(pictures::accounts);
pub(super) const SIGNIN_WELCOME: Script<LiveApp> = at(pictures::signin_welcome);
pub(super) const SIGNIN_INSTANCE: Script<LiveApp> = at(pictures::signin_instance);
pub(super) const SIGNIN_BROWSER: Script<LiveApp> = at(pictures::signin_browser);
pub(super) const SIGNIN_SUCCESS: Script<LiveApp> = at(pictures::signin_success);
pub(super) const SIGNIN_FINALIZING: Script<LiveApp> = at(pictures::signin_finalizing);
pub(super) const BRAIN_OVERVIEW: Script<LiveApp> = at(pictures::brain_overview);
pub(super) const BRAIN_GRAPH: Script<LiveApp> = at(pictures::brain_graph);
pub(super) const BRAIN_ACTIVITY: Script<LiveApp> = at(pictures::brain_activity);
pub(super) const BRAIN_RECALL: Script<LiveApp> = at(pictures::brain_recall);
pub(super) const BRAIN_REVIEW: Script<LiveApp> = at(pictures::brain_review);
pub(super) const BRAIN_EDIT: Script<LiveApp> = at(pictures::brain_edit);
pub(super) const PALETTE_OPEN: Script<LiveApp> = at(pictures::palette_open);
pub(super) const ROW_MENU: Script<LiveApp> = at(pictures::row_menu);
pub(super) const DELETE_DIALOG: Script<LiveApp> = at(pictures::delete_dialog);
pub(super) const NOTICE_TOAST: Script<LiveApp> = at(pictures::notice_toast);
pub(super) const PANE_EMPTY: Script<LiveApp> = at(pictures::pane_empty);
