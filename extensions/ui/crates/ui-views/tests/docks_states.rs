// The docks in every state, in both brands and schemes at Compact, Regular
// and Wide: asking, in flight, refused, refused by policy, offline, a queue
// whose rows bring a request forward, widening, lowered and raised by a
// drag at Compact, and a question; nothing at all when nothing waits. An
// approval is the transcript's card, whole, with nothing of the dock's own.

use systemprompt_ui_views::components::theme::rune::Haptic;
use systemprompt_ui_views::docks::{
    AnswerPhase, DOCK_KEY, DockFeel, DockIntent, DockRequest, option_ref,
};
use systemprompt_ui_views::transcript::{ApprovalPhase, RowRef};

use crate::dp::{
    BRAND, DESKTOP, DpHost, PHONE, apply_d, assert_labelled, assert_still, assert_touch, drag_down,
    find, has, matrix, run_at, settle,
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
        assert!(has(&rt, "fact-rule"), "the rule is the card's own fact");
        let dock = find(&rt, DOCK_KEY);
        let composer = find(&rt, "composer");
        assert!(
            dock.rect[1] + dock.rect[3] <= composer.rect[1] + 0.5,
            "the dock is above the composer"
        );
        assert_labelled(&rt);
        if size == PHONE {
            assert_touch(&rt, "dock-region");
            assert!(has(&rt, "dock-grabber"), "a sheet at Compact");
            assert!(
                dock.rect[0] < 0.5 && dock.rect[2] > size.0 - 0.5,
                "the sheet runs edge to edge: {:?}",
                dock.rect
            );
        } else {
            assert!(
                (dock.rect[0] - composer.rect[0]).abs() < 0.5,
                "same leading edge"
            );
            assert!((dock.rect[2] - composer.rect[2]).abs() < 0.5, "same width");
            assert!(
                !has(&rt, &format!("approve-{call}-keys")),
                "no keycaps drawn in the card"
            );
            assert!(
                find(&rt, &format!("approve-{call}"))
                    .help
                    .is_some_and(|h| h.contains("Approve")),
                "the card's keys are in the button's tooltip"
            );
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
    let scope = find(&rt, "always-root");
    assert!(
        scope.text.unwrap_or_default().contains("*.env"),
        "the card's own confirm step names the scope"
    );
    rt.update(|h, _| {
        assert!(matches!(&h.dock.requests[0], DockRequest::Approval(a) if a.phase == ApprovalPhase::ConfirmingAlways), "nothing widened yet");
    });
    let c = call.clone();
    rt.update(move |h, _| apply_d(h, DockIntent::ConfirmWiden(RowRef(c))));
    settle(&mut rt);
    rt.update(|h, _| {
        assert!(matches!(&h.dock.requests[0], DockRequest::Approval(a) if a.phase == ApprovalPhase::ApprovingAlways));
    });
    let c = call.clone();
    rt.update(move |h, _| {
        let landed = h.dock.confirm(&c);
        assert!(matches!(
            landed.map(|a| a.phase),
            Some(ApprovalPhase::Decided(
                systemprompt_ui_views::transcript::ApprovalDecision::AllowedAlways
            ))
        ));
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

#[test]
fn the_dock_draws_the_cards_own_parts_and_none_of_its_own() {
    for size in [PHONE, DESKTOP] {
        let (host, call) = DpHost::approval(BRAND, false, size);
        let mut rt = run_at(host, size);
        settle(&mut rt);
        for key in ["approval-facts", "approval-actions", "approval-head"] {
            assert!(has(&rt, key), "{key} from the card");
        }
        assert!(
            has(&rt, &format!("approval-always-{call}")),
            "the card's Always allow"
        );
        let own: Vec<String> = rt
            .elements()
            .into_iter()
            .filter_map(|e| e.key)
            .filter(|k| {
                k.starts_with("dock-widen")
                    || k.starts_with("dock-approval")
                    || k.starts_with("widen-")
            })
            .collect();
        assert!(own.is_empty(), "the dock redraws {own:?}");
    }
}

#[test]
fn a_waiting_row_brings_its_request_forward() {
    for size in [PHONE, DESKTOP] {
        let (mut host, call) = DpHost::approval(BRAND, false, size);
        host.dock
            .push_approval("call_9", request("Edit src/main.rs", "src/main.rs", &[]));
        let mut rt = run_at(host, size);
        settle(&mut rt);
        let row = find(&rt, "dock-next-call_9");
        assert!(row.focusable, "a waiting request is a row you can press");
        if size == PHONE {
            assert!(row.rect[3] >= 43.5, "a touch row");
        }
        rt.update(|h, _| apply_d(h, DockIntent::BringForward(RowRef("call_9".to_owned()))));
        settle(&mut rt);
        rt.update(|h, _| assert_eq!(h.dock.head().map(DockRequest::call), Some("call_9")));
        assert!(
            has(&rt, &format!("dock-next-{call}")),
            "the old head waits second"
        );
    }
}

#[test]
fn a_drag_down_the_grabber_lowers_the_sheet() {
    let (host, call) = DpHost::approval(BRAND, false, PHONE);
    let mut rt = run_at(host, PHONE);
    settle(&mut rt);
    drag_down(&mut rt, "dock-grabber", 400.0);
    settle(&mut rt);
    rt.update(|h, _| assert!(h.dock.is_lowered()));
    assert!(has(&rt, &format!("dock-lowered-{call}")));
    assert_touch(&rt, "dock-region");
}

#[test]
fn a_question_in_flight_holds_skip_and_keeps_its_status_line() {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.dock.push_question(question("call_q", false));
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    let before = find(&rt, "dock-question-sending");
    rt.update(|h, _| {
        apply_d(h, DockIntent::ToggleOption(option_ref("call_q", 1)));
        apply_d(h, DockIntent::Answer(RowRef("call_q".to_owned())));
    });
    settle(&mut rt);
    let after = find(&rt, "dock-question-sending");
    assert_eq!(
        before.rect[3], after.rect[3],
        "the status line keeps its place"
    );
    assert_eq!(after.role, "status");
    assert!(after.text.unwrap_or_default().contains("Sending"));
}

// An idle approval card is its content: the actions follow the facts by
// the card's own gap, with no line held for an answer not yet sent.
#[test]
fn an_idle_card_reserves_no_room_for_a_status() {
    let (host, _) = DpHost::approval(BRAND, false, DESKTOP);
    let gap = host.tokens().layout.space.sm;
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    assert!(!has(&rt, "approval-sending"), "no empty status line");
    let (facts, foot) = (
        find(&rt, "approval-facts").rect,
        find(&rt, "approval-foot").rect,
    );
    let band = foot[1] - (facts[1] + facts[3]);
    assert!(
        band <= gap + 0.5,
        "{band} between the facts and the actions"
    );
}

// One quiet line names the request: the card's heading, with no
// "Waiting for you" from the dock above it when nothing waits behind.
#[test]
fn a_lone_approval_has_one_label() {
    let (host, _) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    assert!(has(&rt, "approval-heading"));
    assert!(!has(&rt, "dock-queue-count"));
    let doubled = rt
        .elements()
        .into_iter()
        .filter_map(|e| e.text)
        .any(|w| w.contains("Waiting for you"));
    assert!(!doubled, "a second label over the card");
}

// On a desktop Always allow, Deny and Approve share one row, Always allow
// leading; at Compact each is a full-width row of its own.
#[test]
fn the_actions_share_one_row_on_a_desktop_and_stack_on_a_phone() {
    let (host, call) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    let always = find(&rt, &format!("approval-always-{call}")).rect;
    let deny = find(&rt, &format!("deny-{call}")).rect;
    let approve = find(&rt, &format!("approve-{call}")).rect;
    let mid = |r: [f32; 4]| r[1] + r[3] / 2.0;
    assert!(
        (mid(always) - mid(approve)).abs() < 1.0,
        "{always:?} {approve:?}"
    );
    assert!(
        (mid(deny) - mid(approve)).abs() < 1.0,
        "{deny:?} {approve:?}"
    );
    assert!(
        always[0] < deny[0] && deny[0] < approve[0],
        "leading, then trailing"
    );

    let (host, call) = DpHost::approval(BRAND, false, PHONE);
    let mut rt = run_at(host, PHONE);
    settle(&mut rt);
    let foot = find(&rt, "approval-foot").rect;
    let always = find(&rt, &format!("approval-always-{call}")).rect;
    let deny = find(&rt, &format!("deny-{call}")).rect;
    let approve = find(&rt, &format!("approve-{call}")).rect;
    assert!(always[1] < deny[1] && deny[1] < approve[1], "stacked");
    for r in [always, deny, approve] {
        assert!((r[2] - foot[2]).abs() < 1.0, "full width: {r:?} {foot:?}");
    }
}
