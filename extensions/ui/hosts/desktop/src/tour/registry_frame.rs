//! The frame's flows and sidebar states: selection, Tab order, collapse,
//! the drawer, the inspector and the home page. scripts/check-tour-ledger.sh
//! reads the `id` and `screen` fields of every registry file, so each stays
//! a string literal; an entry without `screen` takes the frame screen from
//! `frame::FRAME`.

use super::frame::{self, FRAME};
use super::{Screen, TourState};

pub const STATES: &[TourState] = &[
    TourState {
        id: "select-session",
        title: "Select a session",
        subject: "header-title-ses_00000000000000000000000001",
        purpose: "Selecting a row opens its session; the title leaves the row for the header",
        script: Screen::Frame(&frame::SELECT),
        ..FRAME
    },
    TourState {
        id: "tab-order",
        title: "Tab order",
        subject: "titlebar",
        purpose: "Tab walks the frame in reading order: title bar, sidebar, session rows",
        script: Screen::Frame(&frame::TAB_ORDER),
        ..FRAME
    },
    TourState {
        id: "sidebar-collapse",
        screen: "sidebar",
        title: "Collapse the sidebar by keyboard",
        subject: "toggle-sidebar",
        purpose: "Tab to the toggle and Space: the sidebar collapses, or the drawer opens at Compact",
        script: Screen::Frame(&frame::COLLAPSE_KEY),
        ..FRAME
    },
    TourState {
        id: "sidebar-expand",
        screen: "sidebar",
        title: "Expand the sidebar again",
        subject: "toggle-sidebar",
        purpose: "Space twice on the toggle: the sidebar collapses and opens with its rows; at Compact the drawer opens and its toggle shuts it",
        script: Screen::Frame(&frame::EXPAND_AGAIN),
        ..FRAME
    },
    TourState {
        id: "keyboard-rove",
        title: "Arrows rove the session list",
        subject: "session-list",
        purpose: "The list is one Tab stop; Down moves focus from row to row",
        script: Screen::Frame(&frame::ROWS),
        ..FRAME
    },
    TourState {
        id: "keyboard-select",
        title: "Enter selects the focused row",
        subject: "titlebar",
        purpose: "Enter on a roved row opens that session in the header",
        script: Screen::Frame(&frame::SPACE_SELECTS),
        ..FRAME
    },
    TourState {
        id: "drawer-open",
        screen: "sidebar",
        title: "Drawer open by keyboard",
        subject: "toggle-sidebar",
        purpose: "At Compact the toggle opens the drawer, which holds focus; wider, it collapses the sidebar",
        script: Screen::Frame(&frame::DRAWER_OPEN),
        ..FRAME
    },
    TourState {
        id: "drawer-closed",
        screen: "sidebar",
        title: "Drawer closed with Escape",
        subject: "toggle-sidebar",
        purpose: "Escape closes the drawer and focus returns to the toggle",
        script: Screen::Frame(&frame::DRAWER_CLOSED),
        ..FRAME
    },
    TourState {
        id: "drawer-edge-drag",
        screen: "sidebar",
        title: "Drawer opened by an edge drag",
        subject: "toggle-sidebar",
        purpose: "A drag past half the drawer, released, leaves it open",
        script: Screen::Frame(&frame::EDGE_DRAG),
        ..FRAME
    },
    TourState {
        id: "inspector-open",
        title: "Inspector open",
        subject: "inspector-empty",
        purpose: "The inspector beside, over or instead of the session, by size class",
        script: Screen::Frame(&frame::INSPECTOR),
        ..FRAME
    },
    TourState {
        id: "collapsed-reading",
        title: "Sidebar collapsed over a session",
        subject: "main",
        purpose: "With the sidebar collapsed the reading column re-centres in the window",
        script: Screen::Frame(&frame::COLLAPSED_READING),
        ..FRAME
    },
    TourState {
        id: "home",
        title: "Home",
        subject: "empty-session",
        purpose: "No session open: the empty session, its greeting over the real composer and the suggestions, centred in the reading column",
        script: Screen::Frame(&frame::HOME),
        ..FRAME
    },
    TourState {
        id: "sidebar-density",
        screen: "sidebar",
        title: "Sidebar density at 1280 by 800",
        subject: "session-list",
        purpose: "Seventeen sessions over three days: rows at the dense height, at least fourteen in view",
        script: Screen::Frame(&frame::DENSITY),
        ..FRAME
    },
    TourState {
        id: "sidebar-destinations",
        screen: "sidebar",
        title: "Sidebar destinations",
        subject: "destination-approvals",
        purpose: "The sidebar foot lists the destinations with their counts",
        script: Screen::Frame(&frame::DESTINATIONS),
        ..FRAME
    },
];
