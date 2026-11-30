// The docks by keyboard alone, counted against the U6 budgets, on the
// approval card's own keys: approving is one chord (Mod+Enter), denying one
// (Mod+Backspace), widening two (A then Mod+Enter) with Escape backing out;
// a single-choice question takes one key; at Compact, Escape lowers the
// sheet. Focus comes back to the composer once nothing waits, every intent
// has a binding, and every binding is in the kit's platform notation.

use std::mem::discriminant;

use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::composer::INPUT_KEY;
use systemprompt_ui_views::docks::{
    DOCK_FOCUS, DockIntent, DockRequest, dock_bindings, option_ref,
};
use systemprompt_ui_views::transcript::{ApprovalPhase, RowRef};

use crate::dp::{BRAND, DESKTOP, DpHost, PHONE, focus_path, focused, has, press, run_at, settle};
use crate::requests::{question, request};

// A chord with the platform's Mod key: Ctrl off macOS, which the docks
// take on every platform.
pub fn press_mod(rt: &mut Runtime<DpHost>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods {
            ctrl: true,
            ..Mods::default()
        },
    });
    rt.frame(1.0 / 60.0);
}

// The host moves focus to a new request as it arrives (not counted as a
// step: the person did nothing).
fn arrive(rt: &mut Runtime<DpHost>) {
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
        press_mod(&mut rt, Key::Enter);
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
fn deny_is_one_chord_and_escape_alone_denies_nothing() {
    let (host, _) = DpHost::approval(BRAND, true, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    press(&mut rt, Key::Escape);
    rt.update(|h, _| assert_eq!(phase(h), Some(ApprovalPhase::Asking)));
    press(&mut rt, Key::Enter);
    rt.update(|h, _| assert_eq!(phase(h), Some(ApprovalPhase::Asking)));
    press_mod(&mut rt, Key::Backspace);
    rt.update(|h, _| assert_eq!(phase(h), Some(ApprovalPhase::Denying)));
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
fn widening_is_two_keys_and_escape_backs_out() {
    let (host, _) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    arrive(&mut rt);
    press(&mut rt, Key::Text("a".to_owned()));
    rt.update(|h, _| {
        assert!(h.dock.widening.is_some());
        assert_eq!(phase(h), Some(ApprovalPhase::ConfirmingAlways));
    });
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
    press_mod(&mut rt, Key::Enter);
    rt.update(|h, _| {
        assert_eq!(phase(h), Some(ApprovalPhase::ApprovingAlways));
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
    press_mod(&mut rt, Key::Enter);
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
        DockIntent::BringForward(row()),
        DockIntent::Collapse,
        DockIntent::Expand,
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

#[test]
fn every_chord_is_in_platform_notation() {
    use systemprompt_ui_views::transcript::Reach;
    for binding in dock_bindings() {
        if let Reach::Chord(keys) = binding.reach {
            assert!(
                !keys.contains("Cmd") && !keys.contains("Ctrl"),
                "{keys} names a platform's key; write Mod"
            );
        }
    }
}
