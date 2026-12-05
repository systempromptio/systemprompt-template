// The docks by keyboard alone, counted against the U6 budgets, on plain
// keys while the dock has focus: allowing is one key (Enter), denying one
// (D), always allowing two (A then Enter), denying with a reason R, the
// words, then Enter; [ and ] step through the queue. Escape backs out of a
// stage or lowers the request and never denies. Focus comes back to the
// composer once nothing waits, every intent has a binding, and every
// binding is in the kit's platform notation. While words are being written
// (a reason, a question's own answer) the dock's letter, digit and bracket
// keys do nothing, and an auto-repeat never decides a request. Only the
// region decides: Enter on one of the frame's buttons presses that button,
// never the region's primary.

use std::mem::discriminant;

use systemprompt_models::session::run::Question;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::composer::INPUT_KEY;
use systemprompt_ui_views::docks::{
    DOCK_FOCUS, DockIntent, DockNotice, DockRequest, NoticeKind, PendingQuestion, PendingReview,
    SendFailure, dock_bindings_in, option_ref,
};
use systemprompt_ui_views::transcript::{ApprovalPhase, RowRef};

use systemprompt_ui_views::components::dock_frame::FRAME_KEY;

use crate::dp::{
    BRAND, DESKTOP, DpHost, PHONE, REGULAR, find, focus_path, focused, has, press, run_at, settle,
};
use crate::requests::{question, request};

// The host moves focus to a new request as it arrives (not counted as a
// step: the person did nothing).
fn arrive(rt: &mut Runtime<DpHost>) {
    rt.update(|_, tx| tx.focus(DOCK_FOCUS, true));
    settle(rt);
    assert_eq!(focused(rt).as_deref(), Some(DOCK_FOCUS));
}

fn letter(rt: &mut Runtime<DpHost>, c: &str) {
    press(rt, Key::Text(c.to_owned()));
}

fn held(rt: &mut Runtime<DpHost>, key: Key) {
    rt.repeat_key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
}

fn phase(host: &DpHost) -> Option<ApprovalPhase> {
    match host.dock.requests().first()? {
        DockRequest::Approval(a) => Some(a.phase.clone()),
        _ => None,
    }
}

fn denied(host: &DpHost) -> bool {
    host.d_intents
        .iter()
        .any(|i| matches!(i, DockIntent::Deny { .. }))
}

#[test]
fn allow_once_is_one_key_and_focus_returns_to_the_composer() {
    for size in [PHONE, DESKTOP] {
        let (host, call) = DpHost::approval(BRAND, false, size);
        let mut rt = run_at(host, size);
        arrive(&mut rt);
        press(&mut rt, Key::Enter);
        rt.update(|h, _| assert_eq!(phase(h), Some(ApprovalPhase::Approving)));
        rt.update(|h, _| assert_eq!(h.d_intents, [DockIntent::Approve(RowRef(call.clone()))]));
        rt.update(|h, _| {
            h.dock.confirm(&call);
        });
        settle(&mut rt);
        assert!(
            focus_path(&rt).contains(INPUT_KEY),
            "focus is back in the composer"
        );
    }
}

#[test]
fn deny_is_one_key() {
    let (host, call) = DpHost::approval(BRAND, true, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    letter(&mut rt, "d");
    rt.update(|h, _| {
        assert_eq!(phase(h), Some(ApprovalPhase::Denying { feedback: None }));
        assert_eq!(h.d_intents, [DockIntent::deny(RowRef(call.clone()))]);
    });
}

#[test]
fn escape_never_denies_in_any_stage() {
    for size in [PHONE, DESKTOP] {
        let (host, _) = DpHost::approval(BRAND, false, size);
        let mut rt = run_at(host, size);
        arrive(&mut rt);
        press(&mut rt, Key::Escape);
        rt.update(|h, _| assert_eq!(phase(h), Some(ApprovalPhase::Asking)));
        rt.update(|h, _| crate::dp::apply_d(h, DockIntent::Expand));
        arrive(&mut rt);
        letter(&mut rt, "a");
        press(&mut rt, Key::Escape);
        rt.update(|h, _| assert_eq!(phase(h), Some(ApprovalPhase::Asking)));
        letter(&mut rt, "r");
        rt.update(|_, tx| tx.focus(DOCK_FOCUS, true));
        press(&mut rt, Key::Escape);
        rt.update(|h, _| {
            assert_eq!(phase(h), Some(ApprovalPhase::Asking));
            assert!(!denied(h), "Escape sent a deny: {:?}", h.d_intents);
        });
    }
}

#[test]
fn a_reason_reaches_the_deny_intent() {
    let (host, call) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    letter(&mut rt, "r");
    settle(&mut rt);
    rt.update(|h, _| assert_eq!(phase(h), Some(ApprovalPhase::GivingReason)));
    assert!(has(&rt, &format!("dock-reason-{call}")));
    let c = call.clone();
    rt.update(move |h, _| h.dock.text_mut(&c).text = "Read .env.example instead".to_owned());
    press(&mut rt, Key::Enter);
    rt.update(|h, _| {
        let want = DockIntent::Deny {
            row: RowRef(call.clone()),
            feedback: Some("Read .env.example instead".to_owned()),
        };
        assert_eq!(h.d_intents.last(), Some(&want));
        assert_eq!(
            phase(h),
            Some(ApprovalPhase::Denying {
                feedback: Some("Read .env.example instead".to_owned())
            })
        );
    });
}

#[test]
fn escape_at_compact_lowers_the_sheet_and_show_raises_it() {
    let (host, call) = DpHost::approval(BRAND, false, PHONE);
    let mut rt = run_at(host, PHONE);
    arrive(&mut rt);
    press(&mut rt, Key::Escape);
    settle(&mut rt);
    rt.update(|h, _| assert!(h.dock.is_lowered()));
    assert!(has(&rt, &format!("dock-lowered-{call}")));
    assert!(!has(&rt, &format!("approve-{call}")));
    rt.update(|h, _| crate::dp::apply_d(h, DockIntent::Expand));
    settle(&mut rt);
    assert!(has(&rt, &format!("approve-{call}")));
}

#[test]
fn always_allow_is_two_keys_and_escape_backs_out() {
    let (host, _) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    letter(&mut rt, "a");
    rt.update(|h, _| assert_eq!(phase(h), Some(ApprovalPhase::Widening)));
    press(&mut rt, Key::Escape);
    rt.update(|h, _| assert_eq!(phase(h), Some(ApprovalPhase::Asking)));
    letter(&mut rt, "a");
    press(&mut rt, Key::Enter);
    rt.update(|h, _| {
        assert_eq!(phase(h), Some(ApprovalPhase::ApprovingAlways));
        assert!(matches!(
            h.d_intents.last(),
            Some(DockIntent::ConfirmWiden(_))
        ));
    });
}

#[test]
fn brackets_step_through_the_queue() {
    let (mut host, call) = DpHost::approval(BRAND, false, DESKTOP);
    host.dock
        .push_approval("call_9", request("Edit src/main.rs", "src/main.rs", &[]));
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    letter(&mut rt, "]");
    rt.update(|h, _| assert_eq!(h.dock.head().map(DockRequest::id), Some("call_9")));
    letter(&mut rt, "[");
    rt.update(move |h, _| assert_eq!(h.dock.head().map(DockRequest::id), Some(call.as_str())));
}

#[test]
fn with_more_waiting_focus_stays_on_the_dock() {
    let (mut host, _) = DpHost::approval(BRAND, false, DESKTOP);
    host.dock
        .push_approval("call_9", request("Edit src/main.rs", "src/main.rs", &[]));
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    press(&mut rt, Key::Enter);
    settle(&mut rt);
    assert!(!focus_path(&rt).contains(INPUT_KEY));
}

#[test]
fn a_digit_answers_a_single_choice_question() {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.dock.push_question(question("call_q", false));
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    letter(&mut rt, "2");
    rt.update(|h, _| {
        assert_eq!(
            h.d_intents,
            [
                DockIntent::ToggleOption(option_ref("call_q", 1)),
                DockIntent::Answer(RowRef("call_q".to_owned())),
            ]
        );
        let q = h.dock.question("call_q").expect("a question");
        assert_eq!(q.answers(), [vec!["SQLite".to_owned()]]);
    });
}

#[test]
fn escape_does_not_skip_a_question() {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.dock.push_question(question("call_q", false));
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    press(&mut rt, Key::Escape);
    rt.update(|h, _| assert!(h.d_intents.is_empty(), "{:?}", h.d_intents));
}

#[test]
fn down_walks_into_the_options() {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.dock.push_question(question("call_q", true));
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    press(&mut rt, Key::Down);
    settle(&mut rt);
    assert_eq!(focused(&rt), Some(option_ref("call_q", 0).0));
}

#[test]
fn down_with_no_options_walks_into_the_own_words_field() {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.dock.push_question(PendingQuestion::new(
        "call_q",
        vec![Question {
            question: "What should the report be called?".to_owned(),
            header: "Name".to_owned(),
            options: Vec::new(),
            multiple: false,
            free_text: false,
        }],
        false,
    ));
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    press(&mut rt, Key::Down);
    settle(&mut rt);
    assert!(
        focus_path(&rt).contains("dock-own-call_q"),
        "focus is in the own-words field, not on a missing option: {}",
        focus_path(&rt)
    );
}

#[test]
fn in_the_reason_stage_only_enter_and_escape_act() {
    let (mut host, call) = DpHost::approval(BRAND, false, DESKTOP);
    host.dock
        .push_approval("call_9", request("Edit src/main.rs", "src/main.rs", &[]));
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    letter(&mut rt, "r");
    rt.update(|h, _| h.d_intents.clear());
    rt.update(|_, tx| tx.focus(DOCK_FOCUS, true));
    settle(&mut rt);
    for c in ["e", "E", "[", "]", "a", "d", "r", "1"] {
        letter(&mut rt, c);
    }
    rt.update(|h, _| {
        assert!(h.d_intents.is_empty(), "{:?}", h.d_intents);
        assert_eq!(phase(h), Some(ApprovalPhase::GivingReason));
        assert_eq!(h.dock.head().map(DockRequest::id), Some(call.as_str()));
    });
    press(&mut rt, Key::Escape);
    rt.update(|h, _| assert_eq!(phase(h), Some(ApprovalPhase::Asking)));
}

#[test]
fn letters_typed_into_the_focused_reason_field_stay_the_fields() {
    let (host, call) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    letter(&mut rt, "r");
    settle(&mut rt);
    assert!(
        focus_path(&rt).contains(&format!("dock-reason-{call}")),
        "the reason field takes focus"
    );
    for c in ["e", "[", "]", "d", "a"] {
        letter(&mut rt, c);
    }
    rt.update(|h, _| {
        let intents: Vec<_> = h
            .d_intents
            .iter()
            .filter(|i| !matches!(i, DockIntent::OpenReason(_)))
            .collect();
        assert!(intents.is_empty(), "{intents:?}");
        assert_eq!(phase(h), Some(ApprovalPhase::GivingReason));
    });
}

#[test]
fn a_started_own_answer_keeps_digits_letters_and_brackets() {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.dock.push_question(question("call_q", false));
    host.dock.text_mut("call_q").text = "Postgres".to_owned();
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    for c in ["2", "e", "[", "]"] {
        letter(&mut rt, c);
    }
    rt.update(|h, _| assert!(h.d_intents.is_empty(), "{:?}", h.d_intents));
}

#[test]
fn a_held_key_never_decides() {
    let (host, _) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    held(&mut rt, Key::Enter);
    held(&mut rt, Key::Text("d".to_owned()));
    rt.update(|h, _| {
        assert!(h.d_intents.is_empty(), "{:?}", h.d_intents);
        assert_eq!(phase(h), Some(ApprovalPhase::Asking));
    });
    letter(&mut rt, "a");
    held(&mut rt, Key::Enter);
    rt.update(|h, _| assert_eq!(phase(h), Some(ApprovalPhase::Widening)));
}

#[test]
fn a_held_key_never_answers_a_question() {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.dock.push_question(question("call_q", false));
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    held(&mut rt, Key::Text("2".to_owned()));
    held(&mut rt, Key::Enter);
    rt.update(|h, _| assert!(h.d_intents.is_empty(), "{:?}", h.d_intents));
}

#[test]
fn a_held_bracket_still_steps_the_queue() {
    let (mut host, _) = DpHost::approval(BRAND, false, DESKTOP);
    host.dock
        .push_approval("call_9", request("Edit src/main.rs", "src/main.rs", &[]));
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    held(&mut rt, Key::Text("]".to_owned()));
    rt.update(|h, _| assert_eq!(h.dock.head().map(DockRequest::id), Some("call_9")));
}

#[test]
fn every_intent_has_a_key_or_a_palette_entry() {
    let row = || RowRef("call".to_owned());
    let all = [
        DockIntent::Approve(row()),
        DockIntent::deny(row()),
        DockIntent::Widen(row()),
        DockIntent::ConfirmWiden(row()),
        DockIntent::CancelWiden(row()),
        DockIntent::OpenReason(row()),
        DockIntent::CancelReason(row()),
        DockIntent::ToggleOption(row()),
        DockIntent::Answer(row()),
        DockIntent::Dismiss(row()),
        DockIntent::Restore(row()),
        DockIntent::Retry(NoticeKind::Offline),
        DockIntent::SignIn,
        DockIntent::EditDraft,
        DockIntent::DiscardDraft,
        DockIntent::Next,
        DockIntent::Previous,
        DockIntent::BringForward(row()),
        DockIntent::ToggleExpand,
        DockIntent::Collapse,
        DockIntent::Expand,
        DockIntent::FocusDock,
    ];
    let bound: Vec<_> = dock_bindings_in(Locale::En)
        .iter()
        .filter_map(|b| b.intent(Some(row())))
        .map(|i| discriminant(&i))
        .collect();
    for intent in &all {
        assert!(
            bound.contains(&discriminant(intent)),
            "{intent:?} is unbound"
        );
    }
}

#[test]
fn no_escape_binding_denies() {
    use systemprompt_ui_views::transcript::Reach;
    for binding in dock_bindings_in(Locale::En) {
        if binding.reach == Reach::Chord("Escape") {
            let intent = binding.intent(Some(RowRef("call".to_owned())));
            assert!(!matches!(intent, Some(DockIntent::Deny { .. })));
        }
    }
}

#[test]
fn every_chord_is_in_platform_notation() {
    use systemprompt_ui_views::transcript::Reach;
    for binding in dock_bindings_in(Locale::En) {
        if let Reach::Chord(keys) = binding.reach {
            assert!(
                !keys.contains("Cmd") && !keys.contains("Ctrl"),
                "{keys} names a platform's key; write Mod"
            );
        }
    }
}

// Focus put on the frame's button keyed `key`, as Tab would.
fn on_button(rt: &mut Runtime<DpHost>, key: &str) {
    let key = key.to_owned();
    rt.update(move |_, tx| tx.focus(&key, true));
    settle(rt);
}

fn approved(host: &DpHost) -> bool {
    host.d_intents
        .iter()
        .any(|i| matches!(i, DockIntent::Approve(_) | DockIntent::ConfirmWiden(_)))
}

#[test]
fn enter_on_the_focused_deny_button_denies_and_never_approves() {
    let (host, call) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    on_button(&mut rt, &format!("deny-{call}"));
    press(&mut rt, Key::Enter);
    rt.update(|h, _| {
        assert!(!approved(h), "Enter on Deny approved: {:?}", h.d_intents);
        assert_eq!(h.d_intents, [DockIntent::deny(RowRef(call.clone()))]);
    });
}

#[test]
fn space_on_the_focused_deny_button_denies() {
    let (host, call) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    on_button(&mut rt, &format!("deny-{call}"));
    letter(&mut rt, " ");
    rt.update(|h, _| assert_eq!(h.d_intents, [DockIntent::deny(RowRef(call.clone()))]));
}

#[test]
fn enter_on_the_focused_always_allow_button_widens() {
    let (host, call) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    on_button(&mut rt, &format!("approval-always-{call}"));
    press(&mut rt, Key::Enter);
    rt.update(|h, _| {
        assert_eq!(h.d_intents, [DockIntent::Widen(RowRef(call.clone()))]);
        assert_eq!(phase(h), Some(ApprovalPhase::Widening));
    });
}

#[test]
fn enter_on_cancel_while_widening_cancels_and_never_confirms() {
    let (host, call) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    letter(&mut rt, "a");
    settle(&mut rt);
    rt.update(|h, _| h.d_intents.clear());
    on_button(&mut rt, &format!("cancel-always-{call}"));
    press(&mut rt, Key::Enter);
    rt.update(|h, _| {
        assert!(!approved(h), "Enter on Cancel confirmed: {:?}", h.d_intents);
        assert_eq!(h.d_intents, [DockIntent::CancelWiden(RowRef(call.clone()))]);
        assert_eq!(phase(h), Some(ApprovalPhase::Asking));
    });
}

#[test]
fn letters_on_a_focused_button_decide_nothing() {
    let (host, call) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    on_button(&mut rt, &format!("deny-reason-{call}"));
    for c in ["a", "d", "e"] {
        letter(&mut rt, c);
    }
    rt.update(|h, _| {
        assert!(h.d_intents.is_empty(), "{:?}", h.d_intents);
        assert_eq!(phase(h), Some(ApprovalPhase::Asking));
    });
}

#[test]
fn enter_on_the_focused_region_still_approves() {
    let (host, call) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    press(&mut rt, Key::Enter);
    rt.update(|h, _| assert_eq!(h.d_intents, [DockIntent::Approve(RowRef(call.clone()))]));
}

#[test]
fn enter_on_a_failed_sends_discard_discards_and_never_retries() {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.dock
        .set_notice(DockNotice::SendFailed(SendFailure::new(
            "The instance did not answer",
        )));
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    on_button(&mut rt, "notice-discard");
    press(&mut rt, Key::Enter);
    rt.update(|h, _| {
        assert!(
            !h.d_intents
                .iter()
                .any(|i| matches!(i, DockIntent::Retry(_))),
            "Enter on Discard retried: {:?}",
            h.d_intents
        );
        assert_eq!(h.d_intents, [DockIntent::DiscardDraft]);
    });
}

#[test]
fn enter_on_a_reviews_write_anyway_never_restores() {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.dock.set_review(PendingReview::new("session_1", None));
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    on_button(&mut rt, "review-keep-writing");
    press(&mut rt, Key::Enter);
    rt.update(|h, _| {
        assert!(
            !h.d_intents
                .iter()
                .any(|i| matches!(i, DockIntent::Restore(_))),
            "Enter on Write anyway restored: {:?}",
            h.d_intents
        );
        assert_eq!(h.d_intents, [DockIntent::Collapse]);
    });
}

fn inside(inner: [f32; 4], outer: [f32; 4]) -> bool {
    inner[0] >= outer[0] - 0.5
        && inner[1] >= outer[1] - 0.5
        && inner[0] + inner[2] <= outer[0] + outer[2] + 0.5
        && inner[1] + inner[3] <= outer[1] + outer[3] + 0.5
}

// The reason field stands inside the dock's frame and the window, wholly
// visible, at Regular and Compact, and holds focus as the stage opens.
#[test]
fn the_reason_field_is_inside_the_dock_and_the_window() {
    for size in [REGULAR, PHONE] {
        let (host, call) = DpHost::approval(BRAND, false, size);
        let mut rt = run_at(host, size);
        arrive(&mut rt);
        letter(&mut rt, "r");
        settle(&mut rt);
        let key = format!("dock-reason-{call}");
        let field = find(&rt, &key);
        let frame = find(&rt, FRAME_KEY);
        let window = [0.0, 0.0, size.0, size.1];
        assert!(
            inside(field.rect, frame.rect),
            "{:?} in {:?}",
            field.rect,
            frame.rect
        );
        assert!(inside(field.rect, window), "{:?} in {size:?}", field.rect);
        assert_eq!(field.visible, field.rect, "nothing clips the field");
        assert!(focus_path(&rt).contains(&key), "the field holds focus");
    }
}
