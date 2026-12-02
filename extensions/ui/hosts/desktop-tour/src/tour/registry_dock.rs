//! The states of the composer's place: what holds it and the flows that
//! answer it by key. scripts/check-tour-ledger.sh reads the `id` and
//! `screen` fields of every registry file, so each stays a string literal.

use super::conversation::TALK;
use super::{Screen, TourState, dock};

pub(super) const STATES: &[TourState] = &[
    TourState {
        id: "approval-widening",
        screen: "dock",
        title: "Always allow, previewed",
        subject: "always-confirm",
        purpose: "Always allow names the rule it would add and waits for Confirm or Cancel",
        script: Screen::Frame(&dock::WIDENING),
        ..TALK
    },
    TourState {
        id: "approval-reason",
        screen: "dock",
        title: "Deny with a reason",
        subject: "dock-reason-call_4",
        purpose: "The reason typed in its field, Deny the primary and Back beside it",
        script: Screen::Frame(&dock::REASON),
        ..TALK
    },
    TourState {
        id: "dock-queue",
        screen: "dock",
        title: "Three requests waiting",
        subject: "dock-held-call_4-queue",
        purpose: "Two approvals and a question: the first held, 1 of 3, with Previous and Next",
        script: Screen::Frame(&dock::QUEUE),
        ..TALK
    },
    TourState {
        id: "dock-expanded",
        screen: "dock",
        title: "Held request expanded",
        subject: "dock-held-call_4-body",
        purpose: "Show more lifts the body's cap; Show less brings it back",
        script: Screen::Frame(&dock::EXPANDED),
        ..TALK
    },
    TourState {
        id: "question-held",
        screen: "dock",
        title: "Question held",
        subject: "dock-held-call_4",
        purpose: "The assistant's question with its options and a field for an answer of one's own",
        script: Screen::Frame(&dock::QUESTION),
        ..TALK
    },
    TourState {
        id: "notice-sign-in",
        screen: "dock",
        title: "Sign-in expired",
        subject: "dock-held-notice-sign-in",
        purpose: "The sign-in lapsed: the notice names the instance and offers Sign in again",
        script: Screen::Frame(&dock::SIGN_IN),
        ..TALK
    },
    TourState {
        id: "notice-offline",
        screen: "dock",
        title: "No connection",
        subject: "dock-held-notice-offline",
        purpose: "Out of reach: what is saved, what waits to send, Retry and Keep writing",
        script: Screen::Frame(&dock::OFFLINE),
        ..TALK
    },
    TourState {
        id: "notice-offline-lowered",
        screen: "dock",
        title: "No connection, lowered",
        subject: "dock-strip-notice-offline",
        purpose: "Lowered to one line over the composer, so writing goes on; Show raises it",
        script: Screen::Frame(&dock::OFFLINE_LOWERED),
        ..TALK
    },
    TourState {
        id: "notice-send-failed",
        screen: "dock",
        title: "Unsent message",
        subject: "dock-held-notice-send-failed",
        purpose: "The send failed: the cause, Retry, Edit draft and Discard, the draft kept",
        script: Screen::Frame(&dock::SEND_FAILED),
        ..TALK
    },
    TourState {
        id: "review-reverted",
        screen: "dock",
        title: "Reverted session under review",
        subject: "dock-held-review-ses_00000000000000000000000001",
        purpose: "The revert is final on the next prompt: Restore, or keep writing",
        script: Screen::Frame(&dock::REVIEW),
        ..TALK
    },
    TourState {
        id: "deny-with-reason",
        group: "flows",
        screen: "dock",
        title: "Deny with a reason by keyboard",
        subject: "transcript",
        purpose: "R opens the field, the reason is typed and Enter denies with it",
        script: Screen::Frame(&dock::DENY_REASON),
        ..TALK
    },
    TourState {
        id: "escape-never-denies",
        group: "flows",
        screen: "dock",
        title: "Escape never denies",
        subject: "dock-region",
        purpose: "Escape on an asking request leaves it held and unanswered",
        script: Screen::Frame(&dock::ESCAPE_KEEPS),
        ..TALK
    },
    TourState {
        id: "queue-step",
        group: "flows",
        screen: "dock",
        title: "Step through the queue",
        subject: "dock-held-call_5",
        purpose: "] and [ step through the waiting requests without reordering them",
        script: Screen::Frame(&dock::QUEUE_STEP),
        ..TALK
    },
];
