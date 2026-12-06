// The approval queue and the request card in every state: loading with the
// rows' geometry, empty, content with how soon the call lapses, a failed
// read with a retry, stale, the card, a decision in flight, the widening
// sheet, a denial with a reason, a refusal and the resolution.

use systemprompt_identifiers::CallId;
use systemprompt_ui_phone::components::locale::Elapsed;
use systemprompt_ui_phone::{HapticKind, Intent, PhoneState, Screen};
use systemprompt_ui_sections::approvals::model::{
    Decision, RecentApproval, RecentOutcome, Widening,
};
use systemprompt_ui_sections::approvals::{
    ApprovalsAnswer, ApprovalsAsked, ApprovalsProblem, QueueStanding, Verdict, answer,
};
use systemprompt_ui_sections::row::RowRef;

use crate::support::{
    COMPACT, approval, assert_touch, find, has, run, settle, signed_in, tap, with_approvals, words,
};

fn queue() -> PhoneState {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Approvals);
    state
}

fn on_request(state: &mut PhoneState, id: &str) {
    state.routes.reset(Screen::Approvals);
    state.routes.push(Screen::Approval(CallId::new(id)));
    state.approvals.opened = Some(RowRef(id.to_owned()));
}

fn decide(id: &str, verdict: Verdict, reason: Option<&str>) -> Intent {
    Intent::Decide {
        id: CallId::new(id),
        verdict,
        reason: reason.map(str::to_owned),
    }
}

#[test]
fn loading_draws_a_skeleton_with_the_rows_geometry() {
    let rt = run(queue(), COMPACT, false);
    let skeleton = find(&rt, "approvals-loading");
    assert_eq!(skeleton.label.as_deref(), Some("Loading approvals"));
    let placeholder = find(&rt, "row-0").rect;
    let mut loaded = queue();
    with_approvals(&mut loaded, vec![approval("a1", 5)]);
    let rt = run(loaded, COMPACT, false);
    let row = find(&rt, "approval-a1").rect;
    assert!(
        (placeholder[0] - row[0]).abs() < 0.5 && (placeholder[2] - row[2]).abs() < 0.5,
        "skeleton sides {placeholder:?} row sides {row:?}"
    );
    assert!(
        (placeholder[3] - row[3]).abs() < 0.5,
        "skeleton height {placeholder:?} row height {row:?}"
    );
}

#[test]
fn empty_says_what_comes_next() {
    let mut state = queue();
    with_approvals(&mut state, Vec::new());
    let rt = run(state, COMPACT, false);
    assert!(has(&rt, "approvals-empty"));
    assert!(words(&rt).contains("Held calls from your sessions appear here"));
}

#[test]
fn a_row_says_who_asks_and_how_soon_it_lapses() {
    let mut state = queue();
    with_approvals(&mut state, vec![approval("a1", 5)]);
    let rt = run(state, COMPACT, false);
    let row = find(&rt, "approval-a1");
    assert_eq!(row.role, "button");
    assert_touch(&rt);
    let label = row.label.unwrap_or_default();
    assert!(
        label.contains("edit") && label.contains("builder") && label.contains("25"),
        "{label}"
    );
}

#[test]
fn a_failed_read_names_its_cause_and_retries() {
    let mut state = queue();
    state.approvals.read_failed = Some(ApprovalsProblem::Said(
        "The instance answered with an error (500). Try again.".to_owned(),
    ));
    let mut rt = run(state, COMPACT, false);
    assert_eq!(find(&rt, "approvals-failed").role, "alert");
    assert!(words(&rt).contains("(500)"));
    let retry = rt
        .elements()
        .into_iter()
        .find(|e| e.label.as_deref() == Some("Retry"))
        .and_then(|e| e.key)
        .expect("a retry action");
    tap(&mut rt, &retry);
    assert!(rt.state.sent.contains(&Intent::Refresh(Screen::Approvals)));
}

#[test]
fn stale_rows_say_when_and_why() {
    let mut state = queue();
    with_approvals(&mut state, vec![approval("a1", 5)]);
    if let Some(queue) = state.approvals.queue.as_mut() {
        queue.standing = QueueStanding::Failing {
            problem: ApprovalsProblem::Unreachable,
            since: Some(Elapsed::Minutes(10)),
        };
    }
    let rt = run(state, COMPACT, false);
    assert!(has(&rt, "approval-a1"));
    let said = words(&rt);
    assert!(said.contains("Shown from 10"), "{said}");
}

#[test]
fn the_row_opens_the_card_with_the_call_and_its_actions() {
    let mut state = queue();
    with_approvals(&mut state, vec![approval("a1", 5)]);
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "approval-a1");
    settle(&mut rt);
    assert!(
        rt.state
            .sent
            .contains(&Intent::OpenApproval(CallId::new("a1")))
    );
    assert_eq!(
        rt.state.routes.top(),
        &Screen::Approval(CallId::new("a1")),
        "the request is pushed over the queue"
    );
    for key in [
        "request-tool",
        "request-agent",
        "request-summary",
        "request-times",
        "allow",
        "allow-lasting",
        "deny",
        "deny-with-reason",
    ] {
        assert!(has(&rt, key), "the card has {key}");
    }
    assert_touch(&rt);
    assert!(words(&rt).contains("Allow for this session"));
}

#[test]
fn a_decision_is_sent_once_with_a_haptic_and_shows_in_flight() {
    let (mut state, platform) = signed_in(COMPACT);
    with_approvals(&mut state, vec![approval("a1", 5)]);
    on_request(&mut state, "a1");
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "allow");
    let allowed = decide("a1", Verdict::Once, None);
    assert_eq!(rt.state.sent.iter().filter(|i| **i == allowed).count(), 1);
    assert_eq!(platform.haptics(), vec![HapticKind::Commit]);
    tap(&mut rt, "deny");
    tap(&mut rt, "allow");
    assert_eq!(
        rt.state
            .sent
            .iter()
            .filter(|i| matches!(i, Intent::Decide { .. }))
            .count(),
        1,
        "the other action is disabled while one is in flight"
    );
}

#[test]
fn an_allow_that_widens_asks_once_more_in_a_sheet_naming_what_it_grants() {
    let (mut state, platform) = signed_in(COMPACT);
    let mut wide = approval("a1", 5);
    wide.widening = Some(Widening::Path {
        path: "/srv/data".to_owned(),
        write: true,
    });
    with_approvals(&mut state, vec![wide]);
    on_request(&mut state, "a1");
    let mut rt = run(state, COMPACT, false);
    assert!(
        !has(&rt, "allow-lasting"),
        "a widening call is never allowed for the session"
    );
    tap(&mut rt, "allow");
    settle(&mut rt);
    assert!(rt.state.sent.is_empty(), "the first press sends nothing");
    assert!(has(&rt, "widening-sheet"), "the confirmation is a sheet");
    assert!(has(&rt, "widening") && has(&rt, "confirm-allow") && has(&rt, "cancel-allow"));
    assert!(words(&rt).contains("Grants write access to /srv/data"));
    assert_touch(&rt);
    tap(&mut rt, "confirm-allow");
    assert!(rt.state.sent.contains(&decide("a1", Verdict::Once, None)));
    assert_eq!(
        platform.haptics(),
        vec![HapticKind::Snap, HapticKind::Commit]
    );
}

#[test]
fn back_closes_the_widening_sheet_before_it_pops_the_request() {
    let (mut state, _) = signed_in(COMPACT);
    let mut wide = approval("a1", 5);
    wide.widening = Some(Widening::Destination {
        host: "example.com".to_owned(),
        port: 443,
    });
    with_approvals(&mut state, vec![wide]);
    on_request(&mut state, "a1");
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "allow");
    settle(&mut rt);
    assert!(words(&rt).contains("example.com:443"));
    rt.update(|s, _| {
        s.back();
    });
    settle(&mut rt);
    assert!(!has(&rt, "confirm-allow"));
    assert_eq!(rt.state.routes.top(), &Screen::Approval(CallId::new("a1")));
    assert_eq!(rt.state.sent.len(), 0);
}

#[test]
fn a_denial_carries_the_reason_typed() {
    let (mut state, platform) = signed_in(COMPACT);
    with_approvals(&mut state, vec![approval("a1", 5)]);
    on_request(&mut state, "a1");
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "deny-with-reason");
    assert!(has(&rt, "deny-reason") && has(&rt, "send-deny"));
    rt.update(|s, _| s.approvals.reason.text = "Use the staging bucket".to_owned());
    rt.frame(1.0 / 60.0);
    tap(&mut rt, "send-deny");
    assert!(
        rt.state
            .sent
            .contains(&decide("a1", Verdict::Deny, Some("Use the staging bucket")))
    );
    assert_eq!(platform.haptics(), vec![HapticKind::Deny]);
}

#[test]
fn a_refused_decision_returns_the_card_to_pending_with_the_reason() {
    let (mut state, platform) = signed_in(COMPACT);
    with_approvals(&mut state, vec![approval("a1", 5)]);
    on_request(&mut state, "a1");
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "allow");
    rt.update(|s, _| {
        let ticket = s.approvals.deciding[0].ticket;
        answer(
            s,
            ApprovalsAnswer::Refused {
                asked: ApprovalsAsked::Decide(ticket),
                problem: ApprovalsProblem::Said(
                    "A policy of the instance refused this.".to_owned(),
                ),
            },
        );
    });
    rt.frame(1.0 / 60.0);
    assert_eq!(find(&rt, "refused").role, "alert");
    assert!(words(&rt).contains("A policy of the instance refused this."));
    assert!(has(&rt, "allow"), "still pending, still decidable");
    assert_eq!(rt.state.approvals.deciding.len(), 0);
    assert_eq!(platform.haptics(), vec![HapticKind::Commit]);
}

#[test]
fn a_call_decided_elsewhere_resolves_with_who_and_when() {
    let (mut state, _) = signed_in(COMPACT);
    with_approvals(&mut state, Vec::new());
    if let Some(queue) = state.approvals.queue.as_mut() {
        queue.recent = vec![RecentApproval {
            call: RowRef("a1".to_owned()),
            tool: "edit".to_owned(),
            summary: "Edit src/lib.rs".to_owned(),
            outcome: RecentOutcome::DecidedElsewhere(Decision::Allowed),
            by: Some("Ada Lovelace".to_owned()),
            ago: Elapsed::Minutes(1),
        }];
    }
    on_request(&mut state, "a1");
    let rt = run(state, COMPACT, false);
    let resolved = find(&rt, "resolved").label.unwrap_or_default();
    assert!(
        resolved.contains("Approved once by Ada Lovelace, 1 min ago"),
        "{resolved}"
    );
    assert!(!has(&rt, "allow"));
}
