// The transcript's tree in each state, in both brands and schemes at Compact,
// Regular and Wide: roles and labels on every pressable, nothing moving on
// the first frame, and the words each state owes the reader.

use systemprompt_models::session::MessageErrorKind;
use systemprompt_ui_views::transcript::{ApprovalDecision, ApprovalOutcome, ApprovalPhase, Load};

use crate::conv::{
    BRAND, SessionHost, assert_labelled, assert_still, assert_targets, find, fixture, has, matrix,
    run_at,
};

fn check(
    host: SessionHost,
    size: (f32, f32),
) -> systemprompt_ui_views::components::theme::rune::Runtime<SessionHost> {
    let t = host.tokens();
    let compact = host.size.is_compact();
    let rt = run_at(host, size);
    assert_still(&rt);
    assert_labelled(&rt);
    if compact {
        assert_targets(&rt, t);
    }
    rt
}

#[test]
fn every_state_draws_in_every_cell() {
    type Make = fn(&mut SessionHost);
    let states: [(&str, Make, &str); 8] = [
        (
            "loading",
            |h| h.transcript.load = Load::Loading,
            "transcript-loading",
        ),
        ("ready", |_| {}, "transcript"),
        (
            "streaming",
            |h| h.transcript = fixture::streaming().1,
            "transcript",
        ),
        (
            "approval",
            |h| h.transcript = fixture::approval().1,
            "held-marker-call_4",
        ),
        ("policy", |h| h.transcript = fixture::policy(), "tool-cause"),
        (
            "error",
            |h| h.transcript = fixture::failed_reply(MessageErrorKind::Api),
            "reply-error",
        ),
        (
            "failed",
            |h| {
                h.transcript.rows = systemprompt_ui_views::transcript::TranscriptRows::default();
                h.transcript.load = Load::Failed {
                    cause: "The instance did not answer".to_owned(),
                };
            },
            "retry-load",
        ),
        (
            "offline",
            |h| {
                h.transcript.rows = systemprompt_ui_views::transcript::TranscriptRows::default();
                h.transcript.load = Load::Offline;
            },
            "offline",
        ),
    ];
    for (brand, dark, size) in matrix() {
        for (name, make, key) in &states {
            let mut host = SessionHost::sized(brand, dark, size);
            make(&mut host);
            let rt = check(host, size);
            assert!(has(&rt, key), "{name} at {size:?}: no {key}");
        }
    }
}

#[test]
fn the_persons_message_is_never_on_a_danger_or_brand_fill() {
    for (brand, dark, size) in matrix() {
        let host = SessionHost::sized(brand, dark, size);
        let k = &host.tokens().kit;
        let forbidden = [k.c.bg_accent, k.c.danger.bg, k.c.danger.icon];
        let ink = k.c.text_base;
        let rt = run_at(host, size);
        let bubbles: Vec<_> = rt
            .elements()
            .into_iter()
            .filter(|e| e.key.as_deref() == Some("bubble"))
            .collect();
        assert!(!bubbles.is_empty());
        for bubble in bubbles {
            assert!(
                !forbidden.contains(&bubble.fill),
                "bubble on {:?}",
                bubble.fill
            );
        }
        assert_eq!(find(&rt, "user-text").text_color, Some(ink));
    }
}

#[test]
fn a_policy_refusal_names_its_cause_and_next_step() {
    let mut host = SessionHost::new(BRAND, false);
    host.transcript = fixture::policy();
    let rt = run_at(host, crate::conv::DESKTOP);
    let cause = find(&rt, "tool-cause-words");
    let words = cause.text.unwrap_or_default();
    assert!(words.contains("not allowed for your role"), "{words}");
    assert!(words.contains("Ask an administrator"), "{words}");
    let rule = find(&rt, "tool-rule").text.unwrap_or_default();
    assert!(rule.contains(fixture::DENY_RULE), "{rule}");
}

#[test]
fn a_failed_reply_offers_a_retry_and_is_assertive() {
    let mut host = SessionHost::new(BRAND, true);
    host.transcript = fixture::failed_reply(MessageErrorKind::Api);
    let rt = run_at(host, crate::conv::DESKTOP);
    assert!(has(&rt, "reply-error"));
    let banner = find(&rt, "reply-error");
    assert_eq!(banner.label.as_deref(), Some("Provider unavailable"));
}

#[test]
fn loading_holds_the_final_layout() {
    for (brand, dark, size) in matrix() {
        let mut loading = SessionHost::sized(brand, dark, size);
        loading.transcript.load = Load::Loading;
        let loading = run_at(loading, size);
        let ready = run_at(SessionHost::sized(brand, dark, size), size);
        for key in ["transcript-pane", "composer-surface"] {
            let (a, b) = (find(&loading, key).rect, find(&ready, key).rect);
            for i in 0..4 {
                assert!(
                    (a[i] - b[i]).abs() < 0.5,
                    "{key} moves on reveal at {size:?}: {a:?} then {b:?}"
                );
            }
        }
        let (a, b) = (
            find(&loading, "skeleton-user").rect,
            find(&ready, "transcript-rows").rect,
        );
        assert!(
            (a[0] - b[0]).abs() < 0.5 && (a[2] - b[2]).abs() < 0.5,
            "the column moves on reveal: {a:?} then {b:?}"
        );
    }
}

// The approval's conversation denied here, with `feedback` as the reason
// the person gave, settled into the transcript's record.
fn denied_with(feedback: Option<&str>) -> (String, SessionHost) {
    let (mut c, _) = fixture::approval();
    let call = c.approvals[0].call.clone();
    c.approvals[0].phase = ApprovalPhase::Denying {
        feedback: feedback.map(str::to_owned),
    };
    c.settle(ApprovalOutcome::Decided(ApprovalDecision::Denied));
    assert_eq!(c.records[0].reason.as_deref(), feedback);
    let mut host = SessionHost::new(BRAND, false);
    host.transcript = c.state();
    (call, host)
}

#[test]
fn a_deny_with_a_reason_shows_the_reason() {
    let (_, host) = denied_with(Some("Read .env.example instead"));
    let rt = run_at(host, crate::conv::DESKTOP);
    let line = find(&rt, "approval-reason");
    let words = line.text.unwrap_or_default();
    assert_eq!(words, "Denied: Read .env.example instead");
}

#[test]
fn a_deny_without_a_reason_draws_no_extra_line() {
    let (call, host) = denied_with(None);
    let rt = run_at(host, crate::conv::DESKTOP);
    assert!(!has(&rt, "approval-reason"));
    assert!(!has(&rt, &format!("approval-record-{call}")));
}
