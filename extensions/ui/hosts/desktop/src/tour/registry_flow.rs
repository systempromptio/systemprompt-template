//! The flows over the frame and the conversation, each a scripted state:
//! the keys a person presses, checked where they leave focus and what they
//! change. scripts/check-tour-ledger.sh reads the `id` and `screen` fields
//! of every registry file, so each stays a string literal.

use super::conversation::{self, TALK};
use super::{Screen, TourState};

pub const STATES: &[TourState] = &[
    TourState {
        id: "first-send",
        group: "flows",
        screen: "composer",
        title: "First send from the empty session",
        subject: "composer-input",
        purpose: "Typing and Enter in the centred composer open the session; the composer flies once to the dock",
        script: Screen::Frame(&conversation::FIRST_SEND),
        ..TALK
    },
    TourState {
        id: "approve-by-key",
        group: "flows",
        screen: "transcript",
        title: "Approve by keyboard",
        subject: "transcript",
        purpose: "Shift+Tab to Approve and Enter: one action answers, focus returns to the composer",
        script: Screen::Frame(&conversation::APPROVE_KEY),
        ..TALK
    },
    TourState {
        id: "deny-by-key",
        group: "flows",
        screen: "transcript",
        title: "Deny by keyboard",
        subject: "transcript",
        purpose: "Shift+Tab to Deny and Enter: one action answers, focus returns to the composer",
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
    TourState {
        id: "inspector-return",
        row: Some("49"),
        group: "flows",
        screen: "frame",
        title: "Inspector opened and closed by key",
        subject: "composer-input",
        purpose: "The details chord opens the inspector and closes it; focus returns to the composer",
        script: Screen::Frame(&conversation::INSPECTOR_RETURN),
        ..TALK
    },
];
