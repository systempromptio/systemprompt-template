//! The flows over the frame and the conversation, each a scripted state:
//! the keys a person presses, checked where they leave focus and what they
//! change. scripts/check-tour-ledger.sh reads the `id` and `screen` fields
//! of every registry file, so each stays a string literal.

use super::conversation::{self, TALK};
use super::{Screen, TourState};

pub(super) const STATES: &[TourState] = &[
    TourState {
        id: "approve-by-key",
        group: "flows",
        screen: "dock",
        title: "Approve by keyboard",
        subject: "composer-input",
        purpose: "Enter on the held request allows it once: the composer is back with focus in it",
        script: Screen::Frame(&conversation::APPROVE_KEY),
        ..TALK
    },
    TourState {
        id: "deny-by-key",
        group: "flows",
        screen: "dock",
        title: "Deny by keyboard",
        subject: "composer-input",
        purpose: "D on the held request denies it: the composer is back with focus in it",
        script: Screen::Frame(&conversation::DENY_KEY),
        ..TALK
    },
    TourState {
        id: "tool-expand-collapse",
        row: Some("43"),
        group: "flows",
        screen: "transcript",
        title: "Expand a tool row and collapse it",
        subject: "transcript",
        purpose: "Space opens the focused tool row in place and Space closes it, focus kept",
        script: Screen::Frame(&conversation::TOOL_TOGGLE),
        ..TALK
    },
    TourState {
        id: "scroll-return",
        group: "flows",
        screen: "transcript",
        title: "Scroll up during a stream and return",
        subject: "transcript",
        purpose: "Rows arrive while scrolled up; Enter on the affordance returns to the end",
        script: Screen::Frame(&conversation::SCROLL_RETURN),
        ..TALK
    },
    TourState {
        id: "new-session-key",
        group: "flows",
        screen: "frame",
        title: "New session by key",
        subject: "empty-session",
        purpose: "The new-session chord leaves the session for the empty session",
        script: Screen::Frame(&conversation::NEW_SESSION_KEY),
        ..TALK
    },
    TourState {
        id: "tab-session",
        row: Some("30"),
        group: "flows",
        screen: "frame",
        title: "Keyboard-only Tab order over a session",
        subject: "frame",
        purpose: "Tab walks the sidebar, the conversation and the composer in reading order",
        script: Screen::Frame(&conversation::TAB_SESSION),
        ..TALK
    },
];
