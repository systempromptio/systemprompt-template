//! The three columns and the working pane: each combination of open sides,
//! the pane floating where it cannot dock and pushed at Compact, the pane
//! empty, the Drive's list, a document under its proposed changes, one
//! artifact of each kind and the subject chip over the composer.
//! scripts/check-tour-ledger.sh reads the `id` and `screen` fields of every
//! registry file, so each stays a string literal.

use super::frame::{self, FRAME};
use super::{Screen, TourState};

pub(super) const STATES: &[TourState] = &[
    TourState {
        id: "three-columns",
        screen: "work-pane",
        title: "Three columns",
        subject: "work-pane",
        purpose: "The sidebar, the conversation and the Drive's list in the working pane side by side; at Compact the pane is a page pushed over the conversation",
        script: Screen::Frame(&frame::THREE_COLUMNS),
        ..FRAME
    },
    TourState {
        id: "columns-sidebar-only",
        screen: "work-pane",
        title: "Sidebar only",
        subject: "main",
        purpose: "The pane closed: the conversation takes its width beside the sidebar and the pane toggle reads Show",
        script: Screen::Frame(&frame::SIDEBAR_ONLY),
        ..FRAME
    },
    TourState {
        id: "columns-pane-only",
        screen: "work-pane",
        title: "Working pane only",
        subject: "work-pane",
        purpose: "The sidebar closed: the conversation sits between the window's edge and the docked pane",
        script: Screen::Frame(&frame::PANE_ONLY),
        ..FRAME
    },
    TourState {
        id: "pane-empty",
        screen: "work-pane",
        title: "Working pane with nothing in it",
        subject: "work-empty",
        purpose: "The pane opened with no subject says in one muted line what it holds",
        script: Screen::Frame(&frame::PANE_EMPTY),
        ..FRAME
    },
    TourState {
        id: "pane-overlay",
        screen: "work-pane",
        title: "Working pane over the conversation",
        subject: "work-pane",
        purpose: "At 800 points the pane cannot dock beside the conversation, so it floats over it with a scrim and the sidebar gives way",
        script: Screen::Frame(&frame::PANE_OVERLAY),
        ..FRAME
    },
    TourState {
        id: "pane-pushed",
        screen: "work-pane",
        title: "Session details as a pushed page",
        subject: "work-pane",
        purpose: "The header's change summary opens the session's details in the pane; at Compact it is a page with a way back to the conversation",
        script: Screen::Frame(&frame::PANE_PUSHED),
        ..FRAME
    },
    TourState {
        id: "pane-proposals",
        screen: "work-pane",
        title: "A document under its proposed changes",
        subject: "proposal-accept-all",
        purpose: "Two open proposals over the launch plan's preview, each with Accept and Reject, and Accept all over them",
        script: Screen::Frame(&frame::PROPOSALS),
        ..FRAME
    },
    TourState {
        id: "subject-chip",
        screen: "work-pane",
        title: "The subject chip over the composer",
        subject: "work-chip",
        purpose: "The conversation is bound to the document in the pane: the chip over the composer names it and offers Clear",
        script: Screen::Frame(&frame::SUBJECT_CHIP),
        ..FRAME
    },
    TourState {
        id: "artifact-table",
        screen: "work-pane",
        title: "A table artifact",
        subject: "artifact-table",
        purpose: "Three rows under their headings, the figures aligned to the end, with Copy in the header",
        script: Screen::Frame(&frame::ARTIFACT_TABLE),
        ..FRAME
    },
    TourState {
        id: "artifact-chart",
        screen: "work-pane",
        title: "A chart artifact",
        subject: "artifact-chart",
        purpose: "The same figures as a bar chart, its summary listing every value",
        script: Screen::Frame(&frame::ARTIFACT_CHART),
        ..FRAME
    },
    TourState {
        id: "artifact-list",
        screen: "work-pane",
        title: "A list artifact",
        subject: "artifact-list",
        purpose: "A checklist with its done marks and details",
        script: Screen::Frame(&frame::ARTIFACT_LIST),
        ..FRAME
    },
    TourState {
        id: "artifact-text",
        screen: "work-pane",
        title: "A text artifact",
        subject: "artifact-text",
        purpose: "A summary in Markdown at the pane's measure",
        script: Screen::Frame(&frame::ARTIFACT_TEXT),
        ..FRAME
    },
    TourState {
        id: "artifact-form",
        screen: "work-pane",
        title: "A form artifact",
        subject: "artifact-form",
        purpose: "A form of every field kind with its submit, required fields marked",
        script: Screen::Frame(&frame::ARTIFACT_FORM),
        ..FRAME
    },
];
