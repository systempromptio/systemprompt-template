//! The composer's place checked on the captured tree, as the rule kinds
//! cannot state it: while a request is held the composer's input is not
//! drawn and the dock frame stands in the composer's slot; the transcript
//! never draws an approval card or an answer to one; a flow that answers
//! by key brings the composer back with focus in it, and Escape answers
//! nothing.

use systemprompt_ui_tour::Capture;
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_views::composer::INPUT_KEY;
use systemprompt_ui_views::docks::{DOCK_FOCUS, DOCK_KEY};

use super::{Screen, find, states};

// Why: the frame's wrapper round whatever stands in the composer's place.
const SLOT: &str = "composer-dock";
const FRAME: &str = "dock-frame";
const ROWS: &str = "transcript-rows";

const HELD: [&str; 12] = [
    "approval-pending",
    "approval-in-flight",
    "approval-refused",
    "approval-widening",
    "approval-reason",
    "dock-queue",
    "dock-expanded",
    "question-held",
    "notice-sign-in",
    "notice-offline",
    "notice-send-failed",
    "review-reverted",
];

fn capture(id: &str) -> Capture {
    find(id)
        .unwrap_or_else(|| panic!("no state {id}"))
        .capture(BRAND_SCHEME[0])
}

fn drawn(got: &Capture, key: &str) -> bool {
    got.geometry
        .iter()
        .any(|g| g.chain.iter().any(|k| k == key))
}

fn within(got: &Capture, outer: &[&str]) -> bool {
    got.geometry
        .iter()
        .any(|g| outer.iter().all(|o| g.chain.iter().any(|k| k == o)))
}

#[test]
fn a_held_request_takes_the_composers_place() {
    for id in HELD {
        let got = capture(id);
        assert!(
            !drawn(&got, INPUT_KEY),
            "{id} draws the composer while a request is held"
        );
        assert!(
            within(&got, &[SLOT, DOCK_KEY, DOCK_FOCUS, FRAME]),
            "{id} draws no dock frame in the composer's place"
        );
    }
}

#[test]
fn a_lowered_notice_keeps_the_composer_under_its_line() {
    let got = capture("notice-offline-lowered");
    assert!(within(&got, &[SLOT, DOCK_KEY, INPUT_KEY]));
    assert!(!drawn(&got, FRAME));
}

// Why: the request is the docks' alone; the transcript shows its waiting
// line and, once decided, its record, never a card to answer.
#[test]
fn the_transcript_never_draws_an_approval_to_answer() {
    let answer = |k: &String| {
        k.starts_with("approval-card-") || k.starts_with("approve-") || k.starts_with("deny-")
    };
    for state in states().filter(|s| matches!(s.script, Screen::Frame(_))) {
        let got = capture(state.id);
        let card = got
            .geometry
            .iter()
            .find(|g| g.chain.iter().any(|k| k == ROWS) && g.chain.iter().any(answer));
        assert!(
            card.is_none(),
            "{} draws {card:?} in the transcript",
            state.id
        );
    }
}

#[test]
fn answering_by_key_brings_the_composer_back_with_focus() {
    for id in ["approve-by-key", "deny-by-key"] {
        let got = capture(id);
        assert!(!drawn(&got, FRAME), "{id} still holds a request");
        let focus = got.focused.as_deref().unwrap_or_default();
        let in_input = got.geometry.iter().any(|g| {
            g.chain.last().map(String::as_str) == Some(focus)
                && g.chain.iter().any(|k| k == INPUT_KEY)
        });
        assert!(
            in_input,
            "{id} leaves focus on {focus:?}, not the composer's input"
        );
    }
}

#[test]
fn escape_leaves_the_request_held_and_unanswered() {
    let got = capture("escape-never-denies");
    assert!(!drawn(&got, INPUT_KEY));
    assert!(drawn(&got, "approve-call_4"));
    assert!(!drawn(&got, "approval-sending"));
}

#[test]
fn the_queue_steps_without_reordering() {
    let got = capture("queue-step");
    assert!(
        drawn(&got, "dock-held-call_5"),
        "] ] [ leaves the second request held"
    );
    assert!(drawn(&got, "dock-held-call_5-queue"));
}

#[test]
fn a_reason_given_by_key_denies_and_records() {
    let got = capture("deny-with-reason");
    assert!(!drawn(&got, FRAME));
    assert!(drawn(&got, INPUT_KEY));
}
