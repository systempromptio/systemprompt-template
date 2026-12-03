//! The page states, part two: Governance, the inbox, Scheduled, the
//! knowledge base, remote control, the instances page and the sign-in
//! gate, each in its frame from the live window's reducer over a reading
//! made by hand (`live::pictures`).
//!
//! Pictures only: `harness-tour` lists and opens them, the tree gate
//! leaves them out until their expectations are written; their screens
//! are in tour/SCREENS.tsv. scripts/check-tour-ledger.sh reads the `id`
//! and `screen` fields of every registry file, so each stays a literal.

use super::pages::{self, PAGE};
use super::{Screen, TourState};

pub(super) const STATES: &[TourState] = &[
    TourState {
        id: "page-governance-list",
        screen: "governance",
        title: "Governance, decisions",
        purpose: "A dozen decisions on the open session, allowed and denied",
        script: Screen::Live(&pages::GOVERNANCE_LIST),
        ..PAGE
    },
    TourState {
        id: "page-governance-open",
        screen: "governance",
        title: "Governance, a decision open",
        purpose: "One denied decision open with its reason and rule",
        script: Screen::Live(&pages::GOVERNANCE_OPEN),
        ..PAGE
    },
    TourState {
        id: "page-governance-empty",
        screen: "governance",
        title: "Governance, no decisions",
        purpose: "The session has had no call ruled yet",
        script: Screen::Live(&pages::GOVERNANCE_EMPTY),
        ..PAGE
    },
    TourState {
        id: "page-governance-pane",
        screen: "governance",
        title: "Governance in the working pane",
        purpose: "The conversation in the centre with Governance in the pane beside it",
        script: Screen::Live(&pages::GOVERNANCE_PANE),
        ..PAGE
    },
    TourState {
        id: "page-inbox-unread",
        screen: "inbox",
        title: "Inbox, unread",
        purpose: "A dozen notices, the first five unread",
        script: Screen::Live(&pages::INBOX_UNREAD),
        ..PAGE
    },
    TourState {
        id: "page-inbox-read",
        screen: "inbox",
        title: "Inbox, all read",
        purpose: "The same dozen notices, every one read",
        script: Screen::Live(&pages::INBOX_READ),
        ..PAGE
    },
    TourState {
        id: "page-inbox-empty",
        screen: "inbox",
        title: "Inbox, empty",
        purpose: "Nothing in the inbox",
        script: Screen::Live(&pages::INBOX_EMPTY),
        ..PAGE
    },
    TourState {
        id: "page-inbox-pane",
        screen: "inbox",
        title: "Inbox in the working pane",
        purpose: "The conversation in the centre with the inbox in the pane beside it",
        script: Screen::Live(&pages::INBOX_PANE),
        ..PAGE
    },
    TourState {
        id: "page-scheduled-list",
        screen: "scheduled",
        title: "Scheduled, routines",
        purpose: "A dozen routines, some paused, some without a schedule",
        script: Screen::Live(&pages::SCHEDULED_LIST),
        ..PAGE
    },
    TourState {
        id: "page-scheduled-detail",
        screen: "scheduled",
        title: "Scheduled, a routine open",
        purpose: "One routine with its schedule, state and runs",
        script: Screen::Live(&pages::SCHEDULED_DETAIL),
        ..PAGE
    },
    TourState {
        id: "page-scheduled-form",
        screen: "scheduled",
        title: "Scheduled, a new routine",
        purpose: "The form for a new routine",
        script: Screen::Live(&pages::SCHEDULED_FORM),
        ..PAGE
    },
    TourState {
        id: "page-knowledge",
        screen: "knowledge",
        title: "Knowledge base",
        purpose: "The knowledge base with no spaces yet",
        script: Screen::Live(&pages::KNOWLEDGE),
        ..PAGE
    },
    TourState {
        id: "page-remote-pairing",
        screen: "remote",
        title: "Remote control, pairing",
        purpose: "Remote control on, connected, showing a pairing code",
        script: Screen::Live(&pages::REMOTE_PAIRING),
        ..PAGE
    },
    TourState {
        id: "page-accounts",
        screen: "accounts",
        title: "Instances",
        purpose: "Three instances, one active, one signed out, one long name",
        script: Screen::Live(&pages::ACCOUNTS),
        ..PAGE
    },
    TourState {
        id: "page-signin-welcome",
        screen: "signin",
        title: "Sign-in, welcome",
        purpose: "The first run greeting with its one action",
        script: Screen::Live(&pages::SIGNIN_WELCOME),
        ..PAGE
    },
    TourState {
        id: "page-signin-instance",
        screen: "signin",
        title: "Sign-in, the instance",
        purpose: "The address field and Continue",
        script: Screen::Live(&pages::SIGNIN_INSTANCE),
        ..PAGE
    },
    TourState {
        id: "page-signin-browser",
        screen: "signin",
        title: "Sign-in, in the browser",
        purpose: "Waiting for the browser with the code to match",
        script: Screen::Live(&pages::SIGNIN_BROWSER),
        ..PAGE
    },
    TourState {
        id: "page-signin-success",
        screen: "signin",
        title: "Sign-in, signed in",
        purpose: "The instance signed in to",
        script: Screen::Live(&pages::SIGNIN_SUCCESS),
        ..PAGE
    },
    TourState {
        id: "page-signin-finalizing",
        screen: "signin",
        title: "Sign-in, first sync",
        purpose: "The first sync four of nine through",
        script: Screen::Live(&pages::SIGNIN_FINALIZING),
        ..PAGE
    },
];
