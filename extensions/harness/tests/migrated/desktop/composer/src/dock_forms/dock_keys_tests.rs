//! What a key does to the request at the head of the docks: Enter, Esc, A and
//! R on a permission request, Enter and Esc on a question, and the keys that
//! do nothing.

use systemprompt_harness_views::docks::dock_model::{DockAction, DockKey, HeadKind, dock_action};

const fn plain(key: &str) -> DockKey<'_> {
    DockKey::Plain {
        key,
        modified: false,
    }
}

fn press(head: HeadKind, key: DockKey<'_>) -> Option<DockAction> {
    dock_action(Some(head), key, false, true)
}

fn press_while_typing(head: HeadKind, key: DockKey<'_>) -> Option<DockAction> {
    dock_action(Some(head), key, true, true)
}

#[test]
fn enter_allows_a_permission_request_once_with_no_further_step() {
    assert_eq!(
        press(HeadKind::Permission, DockKey::Activate),
        Some(DockAction::AllowOnce)
    );
}

#[test]
fn esc_rejects_a_permission_request_without_feedback() {
    assert_eq!(
        press(HeadKind::Permission, DockKey::Dismiss),
        Some(DockAction::Reject)
    );
}

#[test]
fn the_a_key_allows_a_permission_request_always() {
    assert_eq!(
        press(HeadKind::Permission, plain("a")),
        Some(DockAction::AllowAlways)
    );
}

#[test]
#[ignore = "parity ledger: A allows always at once; there is no confirmation step between choosing it and the reply"]
fn always_allow_waits_for_a_confirmation_before_it_replies() {
    assert_ne!(
        press(HeadKind::Permission, plain("a")),
        Some(DockAction::AllowAlways)
    );
}

#[test]
fn r_opens_the_feedback_step_and_keys_typed_into_it_do_not_answer_the_request() {
    assert_eq!(
        press(HeadKind::Permission, plain("r")),
        Some(DockAction::StartRejecting)
    );
    for key in [DockKey::Activate, DockKey::Dismiss, plain("a"), plain("r")] {
        assert_eq!(press_while_typing(HeadKind::Permission, key), None);
    }
}

#[test]
fn a_key_held_with_a_modifier_never_answers_a_request() {
    for head in [HeadKind::Permission, HeadKind::Question] {
        for key in ["a", "r", "c", "v"] {
            let held = DockKey::Plain {
                key,
                modified: true,
            };
            assert_eq!(press(head, held), None);
        }
    }
}

#[test]
fn plain_keys_pick_nothing_and_send_nothing_on_a_question() {
    for key in [" ", "space", "a", "r", "1"] {
        assert_eq!(press(HeadKind::Question, plain(key)), None);
    }
}

#[test]
fn esc_dismisses_a_question_from_the_dock_but_not_from_its_text_field() {
    assert_eq!(
        press(HeadKind::Question, DockKey::Dismiss),
        Some(DockAction::DismissQuestion)
    );
    assert_eq!(
        press_while_typing(HeadKind::Question, DockKey::Dismiss),
        None
    );
}
