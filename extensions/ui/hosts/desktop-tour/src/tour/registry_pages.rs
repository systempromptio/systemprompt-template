//! The page states, part one: Settings at each section, Home and Brain,
//! each in its frame from the live window's reducer over a reading made by
//! hand (`live::pictures`).
//!
//! Pictures only: `harness-tour` lists and opens them, the tree gate
//! leaves them out until their expectations are written; their screens
//! are in tour/SCREENS.tsv. scripts/check-tour-ledger.sh reads the `id`
//! and `screen` fields of every registry file, so each stays a literal.

use super::pages::{self, PAGE};
use super::{Screen, TourState};

pub(super) const STATES: &[TourState] = &[
    TourState {
        id: "page-settings-account",
        screen: "settings",
        title: "Settings, account",
        purpose: "The account section: the instance, the person and the sync, with Sign out",
        script: Screen::Live(&pages::SETTINGS_ACCOUNT),
        ..PAGE
    },
    TourState {
        id: "page-settings-models",
        screen: "settings",
        title: "Settings, models",
        purpose: "The default model chosen from the three the instance serves",
        script: Screen::Live(&pages::SETTINGS_MODELS),
        ..PAGE
    },
    TourState {
        id: "page-settings-agents",
        screen: "settings",
        title: "Settings, agents",
        purpose: "Four agents and three skills, one long name, the default marked",
        script: Screen::Live(&pages::SETTINGS_AGENTS),
        ..PAGE
    },
    TourState {
        id: "page-settings-servers",
        screen: "settings",
        title: "Settings, servers",
        purpose: "Six MCP servers in every state: connected, signing in, failed with its cause, connecting, off",
        script: Screen::Live(&pages::SETTINGS_SERVERS),
        ..PAGE
    },
    TourState {
        id: "page-settings-permissions",
        screen: "settings",
        title: "Settings, permissions",
        purpose: "The rules from the user settings file, each with where it comes from and Remove",
        script: Screen::Live(&pages::SETTINGS_PERMISSIONS),
        ..PAGE
    },
    TourState {
        id: "page-settings-new-rule",
        screen: "settings",
        title: "Settings, a new rule",
        purpose: "The new rule form tried with its pattern empty: the invalid field beside a filled one",
        script: Screen::Live(&pages::SETTINGS_NEW_RULE),
        ..PAGE
    },
    TourState {
        id: "page-settings-appearance",
        screen: "settings",
        title: "Settings, appearance",
        purpose: "Theme, language, text size, zoom and motion",
        script: Screen::Live(&pages::SETTINGS_APPEARANCE),
        ..PAGE
    },
    TourState {
        id: "page-settings-notifications",
        screen: "settings",
        title: "Settings, notifications",
        purpose: "What reaches the person and how",
        script: Screen::Live(&pages::SETTINGS_NOTIFICATIONS),
        ..PAGE
    },
    TourState {
        id: "page-settings-shortcuts",
        screen: "settings",
        title: "Settings, shortcuts",
        purpose: "Every shortcut in its group",
        script: Screen::Live(&pages::SETTINGS_SHORTCUTS),
        ..PAGE
    },
    TourState {
        id: "page-settings-updates",
        screen: "settings",
        title: "Settings, updates",
        purpose: "The version and the update check",
        script: Screen::Live(&pages::SETTINGS_UPDATES),
        ..PAGE
    },
    TourState {
        id: "page-settings-about",
        screen: "settings",
        title: "Settings, about",
        purpose: "The facts about this build, with Copy diagnostics",
        script: Screen::Live(&pages::SETTINGS_ABOUT),
        ..PAGE
    },
    TourState {
        id: "page-home-empty",
        screen: "home",
        title: "Home, a project with no sessions",
        purpose: "The greeting and the composer with nothing listed",
        script: Screen::Live(&pages::HOME_EMPTY),
        ..PAGE
    },
    TourState {
        id: "page-home-sessions",
        screen: "home",
        title: "Home with the project's sessions",
        purpose: "A dozen sessions with long and short titles",
        script: Screen::Live(&pages::HOME_SESSIONS),
        ..PAGE
    },
    TourState {
        id: "page-brain-facts",
        screen: "brain",
        title: "Brain, facts",
        purpose: "A dozen facts with long and short statements, one pinned, some proposed",
        script: Screen::Live(&pages::BRAIN_FACTS),
        ..PAGE
    },
    TourState {
        id: "page-brain-fact",
        screen: "brain",
        title: "Brain, a fact open",
        purpose: "One fact open with its statement, origin and timeline",
        script: Screen::Live(&pages::BRAIN_FACT),
        ..PAGE
    },
    TourState {
        id: "page-brain-proposals",
        screen: "brain",
        title: "Brain, proposals",
        purpose: "Four proposals waiting, each with Accept and Reject",
        script: Screen::Live(&pages::BRAIN_PROPOSALS),
        ..PAGE
    },
    TourState {
        id: "page-brain-pane",
        screen: "brain",
        title: "Brain in the working pane",
        purpose: "The conversation in the centre with Brain in the pane beside it",
        script: Screen::Live(&pages::BRAIN_PANE),
        ..PAGE
    },
];
