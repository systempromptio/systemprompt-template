// The approval queue and the request card in every state: loading with the
// rows' geometry, empty, content with relative time in the row and absolute
// time in its label, error and offline with a retry, stale, the card, a
// decision in flight, the widening sheet, a refusal and the resolution.

use chrono::TimeDelta;
use systemprompt_identifiers::CallId;
use systemprompt_ui_phone::model::{DecidedRow, ListPhase, Tone};
use systemprompt_ui_phone::{HapticKind, Intent, Screen};

use crate::support::{
    COMPACT, approval, find, has, minutes_ago, now, run, settle, signed_in, tap, with_approvals,
    words,
};

fn queue() -> systemprompt_ui_phone::PhoneState {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Approvals);
    state
}

#[test]
fn loading_draws_a_skeleton_with_the_rows_geometry() {
    let mut loading = queue();
    loading.approvals.phase = ListPhase::Loading;
    let rt = run(loading, COMPACT, false);
    let skeleton = find(&rt, "skeleton");
    assert_eq!(skeleton.label.as_deref(), Some("Loading approvals"));
    let placeholder = find(&rt, "row-0").rect;
    let mut loaded = queue();
    with_approvals(&mut loaded, vec![approval("a1", 5)]);
    let rt = run(loaded, COMPACT, false);
    let row = find(&rt, "approval-a1").rect;
    assert!(
        (placeholder[1] - row[1]).abs() < 0.5,
        "skeleton top {placeholder:?} row top {row:?}"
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
    assert!(has(&rt, "empty"));
    assert!(words(&rt).contains("Held calls from your sessions appear here"));
}

#[test]
fn a_row_reads_relative_time_and_its_label_absolute_time() {
    let mut state = queue();
    with_approvals(&mut state, vec![approval("a1", 5)]);
    let rt = run(state, COMPACT, false);
    let row = find(&rt, "approval-a1");
    assert_eq!(row.role, "button");
    let label = row.label.unwrap_or_default();
    assert!(
        label.contains("requested 30 Nov 2026, 08:55 UTC"),
        "{label}"
    );
    assert!(words(&rt).contains("5 min ago"), "{}", words(&rt));
}

#[test]
fn an_error_names_its_cause_and_retries() {
    let mut state = queue();
    state.approvals.phase = ListPhase::Error {
        cause: "The instance answered with an error (500). Try again.".to_owned(),
        offline: false,
    };
    let mut rt = run(state, COMPACT, false);
    assert_eq!(find(&rt, "error").role, "alert");
    let retry = rt
        .elements()
        .into_iter()
        .find(|e| e.label.as_deref() == Some("Try again"))
        .and_then(|e| e.key)
        .expect("a retry action");
    tap(&mut rt, &retry);
    assert!(rt.state.sent.contains(&Intent::Refresh(Screen::Approvals)));
}

#[test]
fn offline_is_a_state_with_a_retry_not_an_error() {
    let mut state = queue();
    state.approvals.phase = ListPhase::Error {
        cause: "The instance could not be reached.".to_owned(),
        offline: true,
    };
    let rt = run(state, COMPACT, false);
    assert!(has(&rt, "offline") && !has(&rt, "error"));
    assert!(words(&rt).contains("You are offline"));
}

#[test]
fn stale_rows_say_when_and_why() {
    let mut state = queue();
    with_approvals(&mut state, vec![approval("a1", 5)]);
    state.approvals.phase = ListPhase::Stale {
        since: minutes_ago(10),
        why: "The instance could not be reached.".to_owned(),
    };
    let rt = run(state, COMPACT, false);
    assert!(has(&rt, "approval-a1"));
    let outdated = find(&rt, "stale").label.unwrap_or_default();
    assert!(outdated.contains("Shown from 10 min ago"), "{outdated}");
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
    for key in [
        "request-tool",
        "request-agent",
        "request-summary",
        "request-times",
        "allow",
        "allow-session",
        "deny",
    ] {
        assert!(has(&rt, key), "the card has {key}");
    }
    let times = find(&rt, "request-times").label.unwrap_or_default();
    assert!(times.contains("Expires 30 Nov 2026, 09:25 UTC"), "{times}");
}

#[test]
fn a_decision_is_sent_once_with_a_haptic_and_shows_in_flight() {
    let (mut state, platform) = signed_in(COMPACT);
    with_approvals(&mut state, vec![approval("a1", 5)]);
    state.routes.reset(Screen::Approvals);
    state.routes.push(Screen::Approval(CallId::new("a1")));
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "allow");
    let decide = Intent::Decide {
        id: CallId::new("a1"),
        allow: true,
    };
    assert_eq!(rt.state.sent.iter().filter(|i| **i == decide).count(), 1);
    assert_eq!(platform.haptics(), vec![HapticKind::Commit]);
    rt.update(|s, _| s.approvals.pending[0].deciding = true);
    rt.frame(1.0 / 60.0);
    tap(&mut rt, "deny");
    assert!(
        !rt.state.sent.contains(&Intent::Decide {
            id: CallId::new("a1"),
            allow: false
        }),
        "the other action is disabled while one is in flight"
    );
}

#[test]
fn an_allow_that_widens_asks_once_more_naming_what_it_grants() {
    let (mut state, platform) = signed_in(COMPACT);
    let mut wide = approval("a1", 5);
    wide.widening = Some("Grants write access to /srv/data".to_owned());
    with_approvals(&mut state, vec![wide]);
    state.routes.reset(Screen::Approvals);
    state.routes.push(Screen::Approval(CallId::new("a1")));
    let mut rt = run(state, COMPACT, false);
    assert!(
        !has(&rt, "allow-session"),
        "a widening call is never allowed for the session"
    );
    tap(&mut rt, "allow");
    assert!(rt.state.sent.is_empty(), "the first press sends nothing");
    assert!(has(&rt, "widening") && has(&rt, "confirm-allow"));
    assert!(words(&rt).contains("/srv/data"));
    tap(&mut rt, "confirm-allow");
    assert!(rt.state.sent.contains(&Intent::Decide {
        id: CallId::new("a1"),
        allow: true
    }));
    assert_eq!(
        platform.haptics(),
        vec![HapticKind::Snap, HapticKind::Commit]
    );
}

#[test]
fn a_refused_decision_returns_the_card_to_pending_with_the_reason() {
    let (mut state, _) = signed_in(COMPACT);
    with_approvals(&mut state, vec![approval("a1", 5)]);
    state.approvals.fault = Some((
        CallId::new("a1"),
        "A policy of the instance refused this.".to_owned(),
    ));
    state.routes.reset(Screen::Approvals);
    state.routes.push(Screen::Approval(CallId::new("a1")));
    let rt = run(state, COMPACT, false);
    assert_eq!(find(&rt, "refused").role, "alert");
    assert!(words(&rt).contains("A policy of the instance refused this."));
    assert!(has(&rt, "allow"), "still pending, still decidable");
}

#[test]
fn a_call_decided_elsewhere_resolves_with_who_and_when() {
    let (mut state, _) = signed_in(COMPACT);
    state.approvals.phase = ListPhase::Empty;
    state.approvals.decided = vec![DecidedRow {
        id: CallId::new("a1"),
        tool: "edit".to_owned(),
        outcome: "Allowed".to_owned(),
        tone: Tone::Good,
        by: None,
        at: now() - TimeDelta::minutes(1),
        elsewhere: true,
    }];
    state.routes.reset(Screen::Approvals);
    state.routes.push(Screen::Approval(CallId::new("a1")));
    let rt = run(state, COMPACT, false);
    let resolved = find(&rt, "resolved").label.unwrap_or_default();
    assert!(
        resolved.contains("Allowed on another device, 30 Nov 2026, 08:59 UTC"),
        "{resolved}"
    );
    assert!(!has(&rt, "allow"));
}
