// The docks by keyboard alone, counted against the U6 budgets: approving
// is one key, widening two, a single-choice question one; focus comes back
// to the composer once nothing waits, and every intent has a binding.

use std::mem::discriminant;

use systemprompt_ui_views::components::theme::rune::Key;
use systemprompt_ui_views::composer::INPUT_KEY;
use systemprompt_ui_views::docks::{
    DOCK_FOCUS, DockIntent, DockRequest, dock_bindings, option_ref,
};
use systemprompt_ui_views::transcript::{ApprovalPhase, RowRef};

use crate::dp::{BRAND, DESKTOP, DpHost, PHONE, focus_path, focused, press, run_at, settle};
use crate::requests::{question, request};

// The host moves focus to a new request as it arrives (not counted as a
// step: the person did nothing).
fn arrive(rt: &mut systemprompt_ui_views::components::theme::rune::Runtime<DpHost>) {
    rt.update(|_, tx| tx.focus(DOCK_FOCUS, true));
    settle(rt);
    assert_eq!(focused(rt).as_deref(), Some(DOCK_FOCUS));
}

fn phase(host: &DpHost) -> Option<ApprovalPhase> {
    match host.dock.requests.first()? {
        DockRequest::Approval(a) => Some(a.phase.clone()),
        DockRequest::Question(_) => None,
    }
}

#[test]
fn approve_is_one_key_and_focus_returns_to_the_composer() {
    for size in [PHONE, DESKTOP] {
        let (host, call) = DpHost::approval(BRAND, false, size);
        let mut rt = run_at(host, size);
        arrive(&mut rt);
        press(&mut rt, Key::Enter);
        rt.update(|h, _| assert_eq!(phase(h), Some(ApprovalPhase::Approving)));
        rt.update(|h, _| assert_eq!(h.d_intents, [DockIntent::Approve(RowRef(call.clone()))]));
        settle(&mut rt);
        assert!(
            focus_path(&rt).contains(INPUT_KEY),
            "focus is back in the composer"
        );
    }
}

#[test]
fn deny_is_one_key() {
    let (host, _) = DpHost::approval(BRAND, true, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    press(&mut rt, Key::Escape);
    rt.update(|h, _| assert_eq!(phase(h), Some(ApprovalPhase::Denying)));
}

#[test]
fn widening_is_two_keys_and_escape_backs_out() {
    let (host, _) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    press(&mut rt, Key::Text("a".to_owned()));
    rt.update(|h, _| assert!(h.dock.widening.is_some()));
    press(&mut rt, Key::Escape);
    rt.update(|h, _| {
        assert!(h.dock.widening.is_none());
        assert_eq!(
            phase(h),
            Some(ApprovalPhase::Asking),
            "backing out denies nothing"
        );
    });
    press(&mut rt, Key::Text("a".to_owned()));
    press(&mut rt, Key::Enter);
    rt.update(|h, _| {
        assert_eq!(phase(h), Some(ApprovalPhase::Approving));
        assert!(matches!(
            h.d_intents.last(),
            Some(DockIntent::ConfirmWiden(_))
        ));
    });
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
    press(&mut rt, Key::Text("2".to_owned()));
    rt.update(|h, _| {
        assert_eq!(
            h.d_intents,
            [
                DockIntent::ToggleOption(option_ref("call_q", 1)),
                DockIntent::Answer(RowRef("call_q".to_owned())),
            ]
        );
        let DockRequest::Question(q) = &h.dock.requests[0] else {
            panic!("a question")
        };
        assert_eq!(q.answers(), [vec!["SQLite".to_owned()]]);
    });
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
fn every_intent_has_a_key_or_a_palette_entry() {
    let row = || RowRef("call".to_owned());
    let all = [
        DockIntent::Approve(row()),
        DockIntent::Deny(row()),
        DockIntent::Widen(row()),
        DockIntent::ConfirmWiden(row()),
        DockIntent::CancelWiden(row()),
        DockIntent::ToggleOption(row()),
        DockIntent::Answer(row()),
        DockIntent::Dismiss(row()),
        DockIntent::FocusDock,
    ];
    let bound: Vec<_> = dock_bindings()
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
