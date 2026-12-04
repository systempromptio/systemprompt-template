//! The page states, part three: Brain at its other tabs and editing a
//! fact, and the window's layers (the palette, a row's menu, a dialog, a
//! toast and the empty working pane), each in its frame from the live
//! window's reducer over a reading made by hand (`live::pictures`).
//!
//! Pictures only: `harness-tour` lists and opens them, the tree gate
//! leaves them out until their expectations are written; their screens
//! are in tour/SCREENS.tsv. scripts/check-tour-ledger.sh reads the `id`
//! and `screen` fields of every registry file, so each stays a literal.

use super::pages::{self, PAGE};
use super::{Screen, TourState};

pub(super) const STATES: &[TourState] = &[
    TourState {
        id: "page-brain-overview",
        screen: "brain",
        title: "Brain, overview",
        purpose: "The totals, three kinds with their health, the recalls of the last thirty days",
        script: Screen::Live(&pages::BRAIN_OVERVIEW),
        ..PAGE
    },
    TourState {
        id: "page-brain-graph",
        screen: "brain",
        title: "Brain, subject graph",
        purpose: "Eleven subjects joined by nine links across three kinds",
        script: Screen::Live(&pages::BRAIN_GRAPH),
        ..PAGE
    },
    TourState {
        id: "page-brain-activity",
        screen: "brain",
        title: "Brain, activity",
        purpose: "Three recalls over two days, one withholding nothing",
        script: Screen::Live(&pages::BRAIN_ACTIVITY),
        ..PAGE
    },
    TourState {
        id: "page-brain-recall",
        screen: "brain",
        title: "Brain, a recall open",
        purpose: "One recall open with the facts it gave and the counts it withheld",
        script: Screen::Live(&pages::BRAIN_RECALL),
        ..PAGE
    },
    TourState {
        id: "page-brain-review",
        screen: "brain",
        title: "Brain, review",
        purpose: "Two resolvable disputes and, read as an admin, two proposals waiting",
        script: Screen::Live(&pages::BRAIN_REVIEW),
        ..PAGE
    },
    TourState {
        id: "page-brain-edit",
        screen: "brain",
        title: "Brain, editing a fact",
        purpose: "One fact open with its declared fields being edited",
        script: Screen::Live(&pages::BRAIN_EDIT),
        ..PAGE
    },
    TourState {
        id: "page-palette-open",
        screen: "home",
        title: "Command palette",
        purpose: "The command palette open over Home",
        script: Screen::Live(&pages::PALETTE_OPEN),
        ..PAGE
    },
    TourState {
        id: "page-row-menu",
        screen: "home",
        title: "A session row's menu",
        purpose: "A session row's menu open in the sidebar over Home",
        script: Screen::Live(&pages::ROW_MENU),
        ..PAGE
    },
    TourState {
        id: "page-delete-dialog",
        screen: "home",
        title: "Delete confirmation",
        purpose: "The dialog asking before a session is deleted",
        script: Screen::Live(&pages::DELETE_DIALOG),
        ..PAGE
    },
    TourState {
        id: "page-notice-toast",
        screen: "home",
        title: "A notice toast",
        purpose: "A toast for a notice that arrived while the inbox was closed",
        script: Screen::Live(&pages::NOTICE_TOAST),
        ..PAGE
    },
    TourState {
        id: "page-pane-empty",
        screen: "home",
        title: "The working pane, empty",
        purpose: "The working pane opened with nothing chosen",
        script: Screen::Live(&pages::PANE_EMPTY),
        ..PAGE
    },
];
