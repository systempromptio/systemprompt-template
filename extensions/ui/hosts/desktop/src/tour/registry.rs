//! Every state of the desktop tour. scripts/check-tour-ledger.sh reads the
//! `id` and `screen` fields of this file, so each stays a string literal; an
//! entry without `screen` takes the frame screen from `frame::FRAME`.

use super::frame::{self, FRAME};
use super::{HELLO, Scheme, Screen, TourState};

pub const STATES: &[TourState] = &[
    TourState {
        id: "hello",
        row: None,
        group: "hello",
        screen: "hello",
        title: "The hello view",
        subject: "greeting",
        purpose: "The greeting, labelled, centred on the page",
        schemes: &[Scheme::Light, Scheme::Dark],
        script: Screen::Hello(&HELLO),
    },
    TourState {
        id: "empty-project",
        row: Some("04"),
        screen: "sidebar",
        title: "Empty project, signed in, synced",
        subject: "sessions-empty",
        purpose: "The empty session list offers New session as its one primary action",
        script: Screen::Frame(&frame::EMPTY_PROJECT),
        ..FRAME
    },
    TourState {
        id: "sidebar-loading",
        screen: "sidebar",
        title: "Sessions loading",
        subject: "sessions-loading",
        purpose: "Skeleton rows in the final row shape, marked busy",
        script: Screen::Frame(&frame::SESSIONS_LOADING),
        ..FRAME
    },
    TourState {
        id: "sidebar-no-matches",
        screen: "sidebar",
        title: "No sessions match the search",
        subject: "sessions-no-matches",
        purpose: "The empty list says the search hides every session and offers Clear search",
        script: Screen::Frame(&frame::NO_MATCHES),
        ..FRAME
    },
    TourState {
        id: "sidebar-collapsed",
        screen: "sidebar",
        title: "Sidebar collapsed",
        subject: "toggle-sidebar",
        purpose: "The collapsed sidebar is out of the tree; the toggle reads Show sidebar",
        script: Screen::Frame(&frame::COLLAPSED),
        ..FRAME
    },
    TourState {
        id: "long-names",
        screen: "frame",
        title: "Long names",
        subject: "project-switcher",
        purpose: "A long project, instance and session title stay in the frame, cut, never overflowing",
        script: Screen::Frame(&frame::LONG_NAMES),
        ..FRAME
    },
    TourState {
        id: "window-off-display",
        row: Some("27"),
        title: "Window on a short display",
        subject: "frame",
        purpose: "A maximised window on a short display keeps the title bar, sidebar and header inside it",
        script: Screen::Frame(&frame::OFF_DISPLAY),
        ..FRAME
    },
    TourState {
        id: "window-restore-frame",
        row: Some("28"),
        title: "Window restored to its earlier frame",
        subject: "frame",
        purpose: "The frame drawn at the restored size, every part in view",
        script: Screen::Frame(&frame::RESTORE_FRAME),
        ..FRAME
    },
    TourState {
        id: "second-start-restore",
        row: Some("29"),
        title: "A second start restores and focuses the window",
        subject: "toggle-sidebar",
        purpose: "The restored window takes keyboard focus on its first control",
        script: Screen::Frame(&frame::SECOND_START),
        ..FRAME
    },
    TourState {
        id: "session-header",
        row: Some("39"),
        screen: "session-header",
        title: "Session header, narrow, under a subagent",
        subject: "header-title-ses_00000000000000000000000002",
        purpose: "A subagent session retrying after a failure, its long title cut in a narrow window",
        script: Screen::Frame(&frame::NESTED_HEADER),
        ..FRAME
    },
    TourState {
        id: "header-loading",
        screen: "session-header",
        title: "Session header loading",
        subject: "header-loading",
        purpose: "The header row in placeholders, marked busy",
        script: Screen::Frame(&frame::HEADER_LOADING),
        ..FRAME
    },
    TourState {
        id: "header-missing",
        screen: "session-header",
        title: "Session missing",
        subject: "header-missing",
        purpose: "A session that is gone says so and offers New session",
        script: Screen::Frame(&frame::HEADER_MISSING),
        ..FRAME
    },
    TourState {
        id: "header-ready",
        screen: "session-header",
        title: "Session header ready",
        subject: "header-title-ses_00000000000000000000000001",
        purpose: "The open session title as the heading with its change summary",
        script: Screen::Frame(&frame::HEADER_READY),
        ..FRAME
    },
    TourState {
        id: "titlebar-platform",
        row: Some("40"),
        screen: "titlebar",
        title: "Title bar",
        subject: "titlebar",
        purpose: "Window controls space, sidebar toggle, project switcher, instance and sync in one row",
        script: Screen::Frame(&frame::TITLEBAR),
        ..FRAME
    },
    TourState {
        id: "titlebar-syncing",
        screen: "titlebar",
        title: "Syncing",
        subject: "sync",
        purpose: "The sync status reads Syncing while the instance sync runs",
        script: Screen::Frame(&frame::SYNCING),
        ..FRAME
    },
    TourState {
        id: "titlebar-no-project",
        screen: "titlebar",
        title: "No project open",
        subject: "project-switcher",
        purpose: "The switcher reads No project and offers to open one",
        script: Screen::Frame(&frame::NO_PROJECT),
        ..FRAME
    },
    TourState {
        id: "sync-failed",
        screen: "titlebar",
        title: "Sync failed",
        subject: "sync-fix",
        purpose: "A failed sync names its cause and offers Retry",
        script: Screen::Frame(&frame::SYNC_FAILED),
        ..FRAME
    },
    TourState {
        id: "sync-offline",
        screen: "titlebar",
        title: "Offline",
        subject: "sync-fix",
        purpose: "The instance is unreachable: the status says so and offers Retry",
        script: Screen::Frame(&frame::SYNC_OFFLINE),
        ..FRAME
    },
    TourState {
        id: "sync-refused",
        screen: "titlebar",
        title: "Sync refused",
        subject: "sync-fix",
        purpose: "The instance refused the sync: the status names it and offers the fix",
        script: Screen::Frame(&frame::SYNC_REFUSED),
        ..FRAME
    },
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
        subject: "sidebar",
        purpose: "Back to the toggle and Space again: the sidebar opens with its rows",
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
        subject: "home",
        purpose: "No session open: the greeting names the next step over the composer",
        script: Screen::Frame(&frame::HOME),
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
