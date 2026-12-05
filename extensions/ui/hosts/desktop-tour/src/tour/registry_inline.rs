//! The inline artifact states: an artifact the agent made, drawn in the
//! conversation's transcript. scripts/check-tour-ledger.sh reads the `id`
//! and `screen` fields of every registry file, so each stays a string
//! literal.

use super::conversation::TALK;
use super::inline;
use super::{Screen, TourState};

pub(super) const STATES: &[TourState] = &[
    TourState {
        id: "inline-table",
        screen: "transcript",
        title: "A table drawn inline",
        subject: "inline-artifact-art-revenue",
        purpose: "The agent's table in the transcript, held to its cap with a fade and an Expand button, the head showing its kind and version",
        script: Screen::Frame(&inline::INLINE_TABLE),
        ..TALK
    },
    TourState {
        id: "inline-table-sorted",
        screen: "transcript",
        title: "A table opened and sorted",
        subject: "inline-artifact-art-revenue",
        purpose: "The table opened with no cap and sorted by revenue, largest first, the header marking the direction",
        script: Screen::Frame(&inline::INLINE_TABLE_SORTED),
        ..TALK
    },
    TourState {
        id: "inline-form",
        screen: "transcript",
        title: "A form drawn inline",
        subject: "inline-artifact-art-seats",
        purpose: "The agent's seat request in the transcript, part filled in, its submit button under the fields",
        script: Screen::Frame(&inline::INLINE_FORM),
        ..TALK
    },
    TourState {
        id: "inline-chart",
        screen: "transcript",
        title: "A chart drawn inline",
        subject: "inline-artifact-art-revenue-chart",
        purpose: "The agent's chart in the transcript with its head and Expand button",
        script: Screen::Frame(&inline::INLINE_CHART),
        ..TALK
    },
    TourState {
        id: "inline-count-list",
        screen: "transcript",
        title: "The chat's artifacts counted and listed",
        subject: "artifacts-list",
        purpose: "The conversation header counts the chat's artifacts; pressed, it lists each with its kind and version",
        script: Screen::Frame(&inline::INLINE_COUNT_LIST),
        ..TALK
    },
    TourState {
        id: "inline-compact",
        screen: "transcript",
        title: "A table drawn inline in a phone-width window",
        subject: "inline-artifact-art-revenue",
        purpose: "The inline table in a window as narrow as a phone's: the head's actions in its overflow, the touch size on every control",
        script: Screen::Frame(&inline::INLINE_COMPACT),
        ..TALK
    },
];
