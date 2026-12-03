// The composer's place in every state, in both brands and schemes at
// Compact, Regular and Wide: the composer alone when nothing waits, and
// otherwise the held request in its place and never the composer beside
// it. An approval asking, in flight, refused, widening and giving a reason;
// a queue shown as "1 of 3" with Previous and Next; a question; the review
// of a reverted session; and the notices, replaced in place, with No
// connection lowered to one line over the composer so drafting goes on.

use systemprompt_screens::run::Question;
use systemprompt_ui_views::components::dock_frame::FRAME_KEY;
use systemprompt_ui_views::components::theme::rune::Haptic;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::docks::{
    AnswerPhase, Attempt, ComposerSlot, DOCK_KEY, DockFeel, DockIntent, DockNotice, DockRequest,
    NoticeKind, PendingQuestion, PendingReview, Rank, SendFailure, composer_slot, option_ref,
};
use systemprompt_ui_views::transcript::{ApprovalDecision, ApprovalOutcome, ApprovalPhase, RowRef};

use crate::dp::{
    BRAND, DESKTOP, DpHost, PHONE, apply_d, assert_labelled, assert_still, assert_touch, drag_down,
    find, has, matrix, run_at, settle,
};
use crate::requests::{question, request};

fn approve(host: &mut DpHost, call: &str) {
    apply_d(host, DockIntent::Approve(RowRef(call.to_owned())));
}

const fn offline(queued: usize) -> DockNotice {
    DockNotice::Offline {
        saved_at_ms: Some(0),
        queued,
        attempt: Attempt::Idle,
    }
}

fn first_phase(host: &DpHost) -> Option<ApprovalPhase> {
    match host.dock.requests().first()? {
        DockRequest::Approval(a) => Some(a.phase.clone()),
        _ => None,
    }
}

#[test]
fn nothing_waits_and_the_composer_stands_alone() {
    for (brand, dark, size) in matrix() {
        let rt = run_at(DpHost::new(brand, dark, size), size);
        assert!(!has(&rt, DOCK_KEY));
        assert!(has(&rt, "composer"));
    }
}

#[test]
fn a_held_request_takes_the_composers_place() {
    for (brand, dark, size) in matrix() {
        let (host, call) = DpHost::approval(brand, dark, size);
        let mut rt = run_at(host, size);
        assert_still(&rt);
        settle(&mut rt);
        assert!(!has(&rt, "composer"), "the composer is not drawn beside it");
        let frame = find(&rt, FRAME_KEY);
        assert!(frame.path.contains("dock-region"), "{}", frame.path);
        assert!(has(&rt, &format!("approve-{call}")));
        assert!(
            !has(&rt, "dock-scrim") && !has(&rt, "dock-float"),
            "nothing floats"
        );
        assert_labelled(&rt);
        if size == PHONE {
            assert_touch(&rt, "dock-region");
            assert!(has(&rt, "dock-grabber"), "a sheet at Compact");
            let dock = find(&rt, DOCK_KEY);
            assert!(
                dock.rect[0] < 0.5 && dock.rect[2] > size.0 - 0.5,
                "the sheet runs edge to edge: {:?}",
                dock.rect
            );
        }
    }
}

#[test]
fn the_composer_returns_when_the_last_request_leaves() {
    let (host, call) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    assert!(!has(&rt, "composer"));
    rt.update(move |h, _| {
        approve(h, &call);
        let record = h.dock.confirm(&call).expect("a record");
        assert_eq!(
            record.outcome,
            ApprovalOutcome::Decided(ApprovalDecision::Allowed)
        );
    });
    settle(&mut rt);
    assert!(has(&rt, "composer"));
    assert!(!has(&rt, DOCK_KEY));
}

#[test]
fn requests_hold_the_place_in_rank_order() {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.dock
        .set_notice(DockNotice::SendFailed(SendFailure::new("Refused")));
    host.dock.set_notice(offline(1));
    host.dock.push_question(question("call_q", false));
    host.dock
        .push_approval("call_a", request("Read .env", ".env", &[]));
    host.dock.set_review(PendingReview::new("session_1", None));
    host.dock
        .set_notice(DockNotice::SignInExpired { instance: None });
    let ranks: Vec<Rank> = host.dock.requests().iter().map(DockRequest::rank).collect();
    assert_eq!(
        ranks,
        [
            Rank::SignInExpired,
            Rank::Review,
            Rank::Approval,
            Rank::Question,
            Rank::Offline,
            Rank::SendFailed,
        ]
    );
    let ComposerSlot::Held { head, at, of } = composer_slot(&host.dock) else {
        panic!("a request is held")
    };
    assert_eq!((head.rank(), at, of), (Rank::SignInExpired, 0, 6));
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    assert!(has(&rt, "notice-sign-in"));
    assert!(has(&rt, "dock-previous") && has(&rt, "dock-next"), "1 of 6");
}

#[test]
fn an_approval_outranks_offline_and_says_the_answer_waits() {
    let (mut host, call) = DpHost::approval(BRAND, false, PHONE);
    host.dock.set_notice(offline(0));
    let mut rt = run_at(host, PHONE);
    settle(&mut rt);
    assert!(has(&rt, "dock-offline"));
    assert!(has(&rt, &format!("approve-{call}")));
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
    rt.update(|h, _| assert_eq!(first_phase(h), Some(ApprovalPhase::Approving)));
}

#[test]
fn a_refusal_rolls_back_with_its_next_step() {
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
        assert!(has(&rt, "approval-next"));
        assert!(has(&rt, &format!("approve-{call}")), "asking again");
        rt.update(|h, _| {
            assert!(matches!(
                first_phase(h),
                Some(ApprovalPhase::Refused { .. })
            ));
        });
    }
}

#[test]
fn always_allow_previews_its_rule_before_it_confirms() {
    let (host, call) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    let c = call.clone();
    rt.update(move |h, _| apply_d(h, DockIntent::Widen(RowRef(c))));
    settle(&mut rt);
    let scope = find(&rt, "always-root");
    assert!(scope.text.unwrap_or_default().contains("*.env"));
    assert!(has(&rt, &format!("approve-always-{call}")));
    assert!(!has(&rt, &format!("approve-{call}")), "one stage at a time");
    rt.update(|h, _| assert_eq!(first_phase(h), Some(ApprovalPhase::Widening)));
    let c = call.clone();
    rt.update(move |h, _| apply_d(h, DockIntent::ConfirmWiden(RowRef(c))));
    rt.update(move |h, _| {
        let record = h.dock.confirm(&call).expect("a record");
        assert_eq!(
            record.outcome,
            ApprovalOutcome::Decided(ApprovalDecision::AllowedAlways)
        );
    });
}

#[test]
fn a_question_lists_its_options_as_one_group() {
    for (brand, dark, size) in matrix() {
        let mut host = DpHost::new(brand, dark, size);
        host.dock.push_question(question("call_q", false));
        let mut rt = run_at(host, size);
        settle(&mut rt);
        assert_eq!(find(&rt, "dock-options-call_q").role, "radiogroup");
        assert_eq!(find(&rt, &option_ref("call_q", 0).0).role, "radio");
        assert!(has(&rt, "dock-own-call_q"), "a free answer is taken");
        assert!(!has(&rt, "composer"));
        assert_labelled(&rt);
        if size == PHONE {
            assert_touch(&rt, "dock-region");
        }
    }
}

#[test]
fn a_question_with_no_options_takes_only_the_typed_answer() {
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
    let q = host.dock.question("call_q").expect("a question");
    assert!(q.takes_own_words(), "no options means own words only");
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    assert!(has(&rt, "dock-own-call_q"), "the input is shown");
    assert!(!has(&rt, "dock-options-call_q"), "no empty option group");
    rt.update(|h, _| {
        apply_d(h, DockIntent::Answer(RowRef("call_q".to_owned())));
        let q = h.dock.question("call_q").expect("a question");
        assert_eq!(q.phase, AnswerPhase::Asking, "nothing typed, nothing sent");
        *h.dock.text_mut("call_q") = TextEdit::new("Q4 summary");
        apply_d(h, DockIntent::Answer(RowRef("call_q".to_owned())));
        let q = h.dock.question("call_q").expect("a question");
        assert_eq!(q.phase, AnswerPhase::Sending);
        assert_eq!(q.answers(), vec![vec!["Q4 summary".to_owned()]]);
    });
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
            .refuse("call_q", "The run ended before the answer arrived");
    });
    settle(&mut rt);
    assert!(has(&rt, "dock-question-refused"));
    rt.update(|h, _| {
        let q = h.dock.question("call_q").expect("a question");
        assert!(matches!(q.phase, AnswerPhase::Refused { .. }));
    });
}

#[test]
fn a_notice_is_replaced_in_place() {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    assert!(host.dock.set_notice(offline(1)));
    assert!(!host.dock.set_notice(offline(1)), "the same notice twice");
    assert!(host.dock.set_notice(offline(3)));
    assert_eq!(host.dock.requests().len(), 1);
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    let queued = find(&rt, "notice-offline-queued");
    assert!(queued.text.unwrap_or_default().contains('3'));
}

#[test]
fn a_lowered_offline_notice_keeps_the_composer() {
    for size in [PHONE, DESKTOP] {
        let mut host = DpHost::new(BRAND, false, size);
        host.dock.set_notice(offline(2));
        let mut rt = run_at(host, size);
        settle(&mut rt);
        assert!(!has(&rt, "composer"));
        rt.update(|h, _| apply_d(h, DockIntent::Collapse));
        settle(&mut rt);
        assert!(has(&rt, "composer"), "the person keeps drafting");
        assert!(has(
            &rt,
            &format!("dock-strip-{}", NoticeKind::Offline.id())
        ));
        assert!(!has(&rt, FRAME_KEY));
    }
}

#[test]
fn a_failed_send_offers_retry_edit_and_discard() {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.dock
        .set_notice(DockNotice::SendFailed(SendFailure::new(
            "The instance did not answer",
        )));
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    for key in [
        "retry-notice-send-failed",
        "notice-edit-draft",
        "notice-discard",
    ] {
        assert!(has(&rt, key), "{key} drawn");
    }
    rt.update(|h, _| apply_d(h, DockIntent::EditDraft));
    settle(&mut rt);
    assert!(has(&rt, "composer"), "the draft is back in the composer");
}

#[test]
fn a_reverted_review_offers_restore() {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.dock.set_review(PendingReview::new("session_1", None));
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    assert!(has(&rt, "restore-review-session_1"));
    assert!(has(&rt, "review-note"));
    rt.update(|h, _| apply_d(h, DockIntent::Collapse));
    settle(&mut rt);
    assert!(has(&rt, "composer") && has(&rt, "dock-strip-review-session_1"));
}

#[test]
fn deciding_confirming_and_refusing_each_raise_a_haptic() {
    let (mut host, call) = DpHost::approval(BRAND, false, PHONE);
    approve(&mut host, &call);
    host.dock.refuse(&call, "Not recorded");
    approve(&mut host, &call);
    assert!(
        host.dock.confirm(&call).is_some(),
        "a record for the transcript"
    );
    assert_eq!(
        host.dock.take_feels(),
        [
            DockFeel::Decide,
            DockFeel::Refusal,
            DockFeel::Decide,
            DockFeel::Success
        ]
    );
    assert!(matches!(DockFeel::Success.haptic(), Haptic::Notify(_)));
    assert_eq!(host.dock.take_feels().len(), 0);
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
fn the_queue_shows_its_place_and_steps() {
    for size in [PHONE, DESKTOP] {
        let (mut host, call) = DpHost::approval(BRAND, false, size);
        host.dock
            .push_approval("call_9", request("Edit src/main.rs", "src/main.rs", &[]));
        let mut rt = run_at(host, size);
        settle(&mut rt);
        let place = find(&rt, &format!("dock-held-{call}-place"));
        assert_eq!(place.text.as_deref(), Some("1 of 2"));
        rt.update(|h, _| apply_d(h, DockIntent::Next));
        settle(&mut rt);
        assert!(has(&rt, "approve-call_9"));
        rt.update(|h, _| assert_eq!(h.dock.head().map(DockRequest::id), Some("call_9")));
    }
}

#[test]
fn a_deny_with_a_reason_settles_into_a_record_carrying_it() {
    let (mut host, call) = DpHost::approval(BRAND, false, DESKTOP);
    let row = RowRef(call.clone());
    apply_d(&mut host, DockIntent::OpenReason(row.clone()));
    host.dock.text_mut(&call).text = "Read .env.example instead".to_owned();
    apply_d(
        &mut host,
        DockIntent::Deny {
            row,
            feedback: Some("Read .env.example instead".to_owned()),
        },
    );
    let record = host
        .dock
        .confirm(&call)
        .expect("a record for the transcript");
    assert_eq!(
        record.outcome,
        ApprovalOutcome::Decided(ApprovalDecision::Denied)
    );
    assert_eq!(record.reason.as_deref(), Some("Read .env.example instead"));
    assert!(record.has_line());
}

#[test]
fn a_plain_deny_or_an_outcome_from_elsewhere_carries_no_reason() {
    let (mut host, call) = DpHost::approval(BRAND, false, DESKTOP);
    apply_d(&mut host, DockIntent::deny(RowRef(call.clone())));
    let record = host
        .dock
        .confirm(&call)
        .expect("a record for the transcript");
    assert_eq!(record.reason, None);
    assert!(
        !record.has_line(),
        "the tool's row already says it was denied"
    );
    let (mut host, call) = DpHost::approval(BRAND, false, DESKTOP);
    let record = host
        .dock
        .settle(
            &call,
            ApprovalOutcome::DecidedElsewhere {
                decision: ApprovalDecision::Denied,
                by: None,
            },
        )
        .expect("a record");
    assert_eq!(record.reason, None);
}
