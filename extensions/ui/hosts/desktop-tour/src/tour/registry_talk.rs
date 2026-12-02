//! The conversation states. scripts/check-tour-ledger.sh reads the `id`
//! and `screen` fields of every registry file, so each stays a string
//! literal.

use super::conversation::{self, TALK};
use super::{Screen, TourState};

pub(super) const STATES: &[TourState] = &[
    TourState {
        id: "talk-ready",
        screen: "transcript",
        title: "Conversation ready",
        subject: "transcript",
        purpose: "Yesterday and today in the reading column: prompts, reasoning, three tool rows and replies",
        script: Screen::Frame(&conversation::READY),
        ..TALK
    },
    TourState {
        id: "talk-loading",
        screen: "transcript",
        title: "Conversation loading",
        subject: "transcript-pane",
        purpose: "Placeholder rows in the final row shape, marked busy",
        script: Screen::Frame(&conversation::LOADING),
        ..TALK
    },
    TourState {
        id: "talk-streaming",
        row: Some("05"),
        screen: "transcript",
        title: "Reply streaming",
        subject: "transcript",
        purpose: "A reply streaming under a running shell tool, the composer offering Stop",
        script: Screen::Frame(&conversation::STREAMING),
        ..TALK
    },
    TourState {
        id: "talk-new-below",
        row: Some("42"),
        screen: "transcript",
        title: "New messages below",
        subject: "new-below",
        purpose: "Scrolled up during a stream: the affordance says how many rows wait below",
        script: Screen::Frame(&conversation::NEW_BELOW),
        ..TALK
    },
    TourState {
        id: "tool-open",
        row: Some("06"),
        screen: "transcript",
        title: "Tool rows open",
        subject: "transcript",
        purpose: "Read, edit with its diff and shell with its output, each opened in place",
        script: Screen::Frame(&conversation::TOOL_OPEN),
        ..TALK
    },
    TourState {
        id: "approval-pending",
        screen: "dock",
        title: "Approval pending",
        subject: "dock-held-call_4",
        purpose: "The request in the composer's place says what allowing will do; its call waits in the transcript",
        script: Screen::Frame(&conversation::APPROVAL),
        ..TALK
    },
    TourState {
        id: "approval-in-flight",
        screen: "dock",
        title: "Approval in flight",
        subject: "approve-call_4",
        purpose: "Allow once busy, every action at its size, until the server confirms",
        script: Screen::Frame(&conversation::APPROVING),
        ..TALK
    },
    TourState {
        id: "approval-confirmed",
        screen: "dock",
        title: "Approval confirmed",
        subject: "transcript",
        purpose: "The confirmed request leaves for its record on the call, and the composer is back",
        script: Screen::Frame(&conversation::CONFIRMED),
        ..TALK
    },
    TourState {
        id: "approval-refused",
        screen: "dock",
        title: "Approval refused",
        subject: "dock-held-call_4",
        purpose: "The server refused the answer: the request rolls back to asking with the cause",
        script: Screen::Frame(&conversation::REFUSED),
        ..TALK
    },
    TourState {
        id: "tool-denied-rule",
        row: Some("10a"),
        screen: "transcript",
        title: "Tool denied by a rule",
        subject: "transcript",
        purpose: "A call a permission rule denied names the rule and the way forward",
        script: Screen::Frame(&conversation::RULE),
        ..TALK
    },
    TourState {
        id: "tool-denied-instance",
        row: Some("10b"),
        screen: "transcript",
        title: "Tool denied by the instance",
        subject: "transcript",
        purpose: "A call the instance policy denied says so and what to ask for",
        script: Screen::Frame(&conversation::POLICY),
        ..TALK
    },
    TourState {
        id: "message-chrome",
        row: Some("44a"),
        screen: "transcript",
        title: "Message footers and an error row",
        subject: "transcript",
        purpose: "A failed reply keeps its text, names the provider error and offers Retry",
        script: Screen::Frame(&conversation::ERROR),
        ..TALK
    },
    TourState {
        id: "talk-failed",
        screen: "transcript",
        title: "Conversation failed to load",
        subject: "transcript-pane",
        purpose: "The conversation could not load: the cause, the next step and Try again",
        script: Screen::Frame(&conversation::FAILED),
        ..TALK
    },
    TourState {
        id: "send-failed",
        screen: "composer",
        title: "Message not sent",
        subject: "send-failed",
        purpose: "The draft is kept, the banner names the cause and the next step",
        script: Screen::Frame(&conversation::SEND_FAILED),
        ..TALK
    },
    TourState {
        id: "talk-offline",
        screen: "transcript",
        title: "Offline",
        subject: "transcript-pane",
        purpose: "The history stays readable under a banner saying the instance is unreachable",
        script: Screen::Frame(&conversation::OFFLINE),
        ..TALK
    },
    TourState {
        id: "history-backfill",
        row: Some("46"),
        screen: "transcript",
        title: "Earlier history not loaded",
        subject: "transcript",
        purpose: "The list opens with the way to load the earlier turns",
        script: Screen::Frame(&conversation::PARTIAL),
        ..TALK
    },
    TourState {
        id: "talk-empty",
        screen: "composer",
        title: "Empty session",
        subject: "empty-session",
        purpose: "No session open: the wordmark over the centred composer and suggestions",
        script: Screen::Frame(&conversation::EMPTY),
        ..TALK
    },
    TourState {
        id: "composer-attachment",
        row: Some("11"),
        screen: "composer",
        title: "Composer with attachments",
        subject: "composer-surface",
        purpose: "The draft with two file chips, each removable, over the action row",
        script: Screen::Frame(&conversation::ATTACHMENTS),
        ..TALK
    },
    TourState {
        id: "compaction",
        row: Some("17"),
        screen: "transcript",
        title: "Compaction notice",
        subject: "transcript",
        purpose: "The divider saying earlier turns were summarised, then the reply",
        script: Screen::Frame(&conversation::COMPACTED),
        ..TALK
    },
    TourState {
        id: "revert-result",
        row: Some("18a"),
        screen: "session-header",
        title: "Revert result",
        subject: "session-header",
        purpose: "The header marks the session reverted over its transcript",
        script: Screen::Frame(&conversation::REVERTED),
        ..TALK
    },
    TourState {
        id: "transcript-reveal",
        row: Some("33"),
        screen: "transcript",
        title: "Long transcript opened cold",
        subject: "transcript",
        purpose: "Forty turns opened cold land at the end",
        script: Screen::Frame(&conversation::LONG),
        ..TALK
    },
    TourState {
        id: "markdown-geometry",
        row: Some("45a"),
        screen: "transcript",
        title: "Markdown",
        subject: "transcript",
        purpose: "A table, a list, an overflowing code block, inline code and a link in a reply",
        script: Screen::Frame(&conversation::MARKDOWN),
        ..TALK
    },
    TourState {
        id: "todo-subagent",
        row: Some("07"),
        screen: "transcript",
        title: "Todo list and a subagent row",
        subject: "transcript",
        purpose: "The todo tool row with its three lines and a subagent task beside it",
        script: Screen::Frame(&conversation::PLAN),
        ..TALK
    },
    TourState {
        id: "composer-geometry",
        row: Some("36"),
        screen: "composer",
        title: "A long prompt in a narrow window",
        subject: "composer-input",
        purpose: "The draft grows to its cap and scrolls, clear of the transcript",
        script: Screen::Frame(&conversation::LONG_PROMPT),
        ..TALK
    },
];
