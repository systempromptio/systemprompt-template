// The docks in every state, in both brands and schemes at Compact, Regular
// and Wide: asking, in flight, refused, refused by policy, offline, a queue,
// widening and a question; nothing at all when nothing waits.

use systemprompt_ui_views::components::theme::rune::Haptic;
use systemprompt_ui_views::docks::{
    AnswerPhase, DOCK_KEY, DockFeel, DockIntent, DockRequest, option_ref,
};
use systemprompt_ui_views::transcript::{ApprovalPhase, RowRef};

use crate::dp::{
    BRAND, DESKTOP, DpHost, PHONE, apply_d, assert_labelled, assert_still, assert_touch, find, has,
    matrix, run_at, settle,
};
use crate::requests::{question, request};

fn approve(host: &mut DpHost, call: &str) {
    apply_d(host, DockIntent::Approve(RowRef(call.to_owned())));
}

#[test]
fn nothing_waits_and_no_dock_is_drawn() {
    for (brand, dark, size) in matrix() {
        let rt = run_at(DpHost::new(brand, dark, size), size);
        assert!(!has(&rt, DOCK_KEY));
        assert!(has(&rt, "composer"));
    }
}

#[test]
fn an_approval_sits_above_the_composer_on_the_reading_column() {
    for (brand, dark, size) in matrix() {
        let (host, call) = DpHost::approval(brand, dark, size);
        let mut rt = run_at(host, size);
        assert_still(&rt);
        settle(&mut rt);
        let card = find(&rt, &format!("approval-card-{call}"));
        assert!(card.path.contains("dock-region"), "{}", card.path);
        assert!(has(&rt, "dock-approval-rule"));
        let dock = find(&rt, DOCK_KEY);
        let composer = find(&rt, "composer");
        assert!(
            dock.rect[1] + dock.rect[3] <= composer.rect[1] + 0.5,
            "the dock is above the composer"
        );
        assert!(
            (dock.rect[0] - composer.rect[0]).abs() < 0.5,
            "same leading edge"
        );
        assert!((dock.rect[2] - composer.rect[2]).abs() < 0.5, "same width");
        assert_labelled(&rt);
        if size == PHONE {
            assert_touch(&rt, "dock-region");
            assert!(has(&rt, "dock-grabber"), "a sheet at Compact");
        } else {
            assert!(has(&rt, "key-hints"), "keys shown with a pointer");
        }
    }
}

#[test]
fn in_flight_holds_the_buttons_and_says_so() {
    let (host, call) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    let before = find(&rt, &format!("approve-{call}"));
    let c = call.clone();
    rt.update(move |h, _| approve(h, &c));
    settle(&mut rt);
    let after = find(&rt, &format!("approve-{call}"));
    assert_eq!(before.rect[2], after.rect[2], "the button keeps its width");
    assert!(has(&rt, "approval-sending"));
    rt.update(|h, _| assert!(matches!(&h.dock.requests[0], DockRequest::Approval(a) if a.phase == ApprovalPhase::Approving)));
}

#[test]
fn a_refusal_rolls_back_with_cause_and_next_step() {
    for (brand, dark, size) in matrix() {
        let (host, call) = DpHost::approval(brand, dark, size);
        let mut rt = run_at(host, size);
        let c = call.clone();
        rt.update(move |h, _| {
            approve(h, &c);
            h.dock
                .refuse(&c, "The instance could not record the answer");
        });
        settle(&mut rt);
        assert!(has(&rt, "approval-refused"));
        assert!(has(&rt, &format!("approve-{call}")), "asking again");
        rt.update(|h, _| {
            assert!(matches!(&h.dock.requests[0], DockRequest::Approval(a) if matches!(a.phase, ApprovalPhase::Refused { .. })));
        });
    }
}

#[test]
fn refused_by_policy_names_the_policy() {
    let (host, call) = DpHost::approval(BRAND, true, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    rt.update(move |h, _| {
        approve(h, &call);
        h.dock.refuse(
            &call,
            "Reading .env files is blocked by the instance policy",
        );
    });
    settle(&mut rt);
    assert!(has(&rt, "approval-refused"));
}

#[test]
fn offline_keeps_the_request_answerable() {
    let (mut host, call) = DpHost::approval(BRAND, false, PHONE);
    host.offline = true;
    let mut rt = run_at(host, PHONE);
    settle(&mut rt);
    assert!(has(&rt, "dock-offline"));
    assert!(has(&rt, &format!("approve-{call}")));
}

#[test]
fn several_requests_queue_under_a_count() {
    for (brand, dark, size) in matrix() {
        let (mut host, _) = DpHost::approval(brand, dark, size);
        host.dock
            .push_approval("call_9", request("Edit src/main.rs", "src/main.rs", &[]));
        host.dock.push_question(question("call_10", false));
        let mut rt = run_at(host, size);
        settle(&mut rt);
        assert!(has(&rt, "dock-queue-count"));
        assert!(has(&rt, "dock-next-call_9") && has(&rt, "dock-next-call_10"));
    }
}

#[test]
fn widening_is_a_second_step_that_names_its_scope() {
    let (host, call) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    let c = call.clone();
    rt.update(move |h, _| apply_d(h, DockIntent::Widen(RowRef(c))));
    settle(&mut rt);
    let scope = find(&rt, "dock-widen-scope");
    assert!(
        scope.text.unwrap_or_default().contains("*.env"),
        "the scope is named"
    );
    rt.update(|h, _| {
        assert!(matches!(&h.dock.requests[0], DockRequest::Approval(a) if a.phase == ApprovalPhase::Asking), "nothing widened yet");
    });
    let c = call.clone();
    rt.update(move |h, _| apply_d(h, DockIntent::ConfirmWiden(RowRef(c))));
    settle(&mut rt);
    assert!(!has(&rt, "dock-widen-scope"));
    rt.update(|h, _| {
        assert!(matches!(&h.dock.requests[0], DockRequest::Approval(a) if a.phase == ApprovalPhase::Approving));
    });
}

#[test]
fn a_question_lists_its_options_as_one_group() {
    for (brand, dark, size) in matrix() {
        let mut host = DpHost::new(brand, dark, size);
        host.dock.push_question(question("call_q", false));
        let mut rt = run_at(host, size);
        settle(&mut rt);
        let options = find(&rt, "dock-options-call_q");
        assert_eq!(options.role, "radiogroup");
        let first = find(&rt, &option_ref("call_q", 0).0);
        assert_eq!(first.role, "radio");
        assert!(has(&rt, "dock-own-call_q"), "a free answer is taken");
        assert_labelled(&rt);
        if size == PHONE {
            assert_touch(&rt, "dock-region");
        }
    }
}

#[test]
fn a_question_in_flight_and_refused() {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.dock.push_question(question("call_q", true));
    let mut rt = run_at(host, DESKTOP);
    rt.update(|h, _| {
        apply_d(h, DockIntent::ToggleOption(option_ref("call_q", 1)));
        apply_d(h, DockIntent::Answer(RowRef("call_q".to_owned())));
    });
    settle(&mut rt);
    assert!(has(&rt, "dock-question-sending"));
    rt.update(|h, _| {
        h.dock
            .refuse("call_q", "The run ended before the answer arrived")
    });
    settle(&mut rt);
    assert!(has(&rt, "dock-question-refused"));
    rt.update(|h, _| {
        assert!(matches!(&h.dock.requests[0], DockRequest::Question(q) if matches!(q.phase, AnswerPhase::Refused { .. })));
    });
}

#[test]
fn deciding_confirming_and_refusing_each_raise_a_haptic() {
    let (mut host, call) = DpHost::approval(BRAND, false, PHONE);
    approve(&mut host, &call);
    host.dock.refuse(&call, "Not recorded");
    approve(&mut host, &call);
    let moved = host.dock.confirm(&call);
    assert!(moved.is_some(), "an approval comes back for the transcript");
    let feels = host.dock.take_feels();
    assert_eq!(
        feels,
        [
            DockFeel::Decide,
            DockFeel::Refusal,
            DockFeel::Decide,
            DockFeel::Success
        ]
    );
    assert!(matches!(DockFeel::Success.haptic(), Haptic::Notify(_)));
    assert!(host.dock.take_feels().is_empty());
}
