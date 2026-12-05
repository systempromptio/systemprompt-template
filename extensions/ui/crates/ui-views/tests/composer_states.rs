// The composer's tree in each state, in both brands and schemes at Compact,
// Regular and Wide: send disabled, ready, sending, stop while streaming, a
// failed send that keeps the draft, attachments, and the dock lifted over
// the keyboard and the safe area, which the frame takes as its bottom inset.

use std::path::PathBuf;

use systemprompt_models::session::run::AttachmentInput;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::SendPhase;

use crate::conv::{
    BRAND, DESKTOP, PHONE, SessionHost, assert_labelled, assert_still, assert_targets, find, has,
    matrix, run_at,
};

fn send_label(
    rt: &systemprompt_ui_views::components::theme::rune::Runtime<SessionHost>,
) -> Option<String> {
    // Why: the kit's icon button names its pressable part, which may sit
    // inside the element the key lands on.
    rt.elements()
        .into_iter()
        .filter(|e| e.path.contains("/send") && !e.exiting)
        .find_map(|e| e.label)
}

fn send_text(
    rt: &systemprompt_ui_views::components::theme::rune::Runtime<SessionHost>,
) -> Option<String> {
    rt.elements()
        .into_iter()
        .filter(|e| e.path.contains("/send") && !e.exiting)
        .find_map(|e| e.text)
}

#[test]
fn every_state_draws_in_every_cell() {
    type Make = fn(&mut SessionHost);
    let states: [(&str, Make); 6] = [
        ("idle", |_| {}),
        ("typed", |h| {
            h.composer.draft = TextEdit::new("Add a test for the expired token");
        }),
        ("sending", |h| {
            h.composer.draft = TextEdit::new("Add a test");
            h.composer.phase = SendPhase::Sending;
        }),
        ("streaming", |h| h.composer.phase = SendPhase::Streaming),
        ("failed", |h| {
            h.composer.draft = TextEdit::new("Add a test");
            h.composer.phase = SendPhase::Failed {
                cause: "The instance did not answer".to_owned(),
            };
        }),
        ("attachments", |h| {
            h.composer.attachments = vec![
                AttachmentInput::Path(PathBuf::from("src/auth/login.rs")),
                AttachmentInput::Path(PathBuf::from("Cargo.toml")),
            ];
        }),
    ];
    for (brand, dark, size) in matrix() {
        for (name, make) in &states {
            let mut host = SessionHost::sized(brand, dark, size);
            make(&mut host);
            let t = host.tokens();
            let compact = host.size.is_compact();
            let rt = run_at(host, size);
            assert_still(&rt);
            assert_labelled(&rt);
            if compact {
                assert_targets(&rt, t);
            }
            assert!(has(&rt, "composer-surface"), "{name}: no composer");
        }
    }
}

#[test]
fn send_follows_the_draft_and_the_run() {
    // Why: a desktop's Send and Sending are the arrow icon, named by its
    // label; Stop is worded.
    let rt = run_at(SessionHost::new(BRAND, false), DESKTOP);
    assert_eq!(send_label(&rt).as_deref(), Some("Send"));
    assert_eq!(send_text(&rt), None, "the desktop's Send is an icon");
    let rt = run_at(SessionHost::sized(BRAND, false, PHONE), PHONE);
    assert_eq!(send_text(&rt).as_deref(), Some("Send"));
    let mut host = SessionHost::new(BRAND, false);
    host.composer.phase = SendPhase::Streaming;
    let rt = run_at(host, DESKTOP);
    assert_eq!(send_text(&rt).as_deref(), Some("Stop"));
    let mut host = SessionHost::new(BRAND, false);
    host.composer.draft = TextEdit::new("x");
    host.composer.phase = SendPhase::Sending;
    let rt = run_at(host, DESKTOP);
    assert_eq!(send_label(&rt).as_deref(), Some("Sending"));
}

#[test]
fn a_failed_send_keeps_the_draft_and_says_why() {
    let mut host = SessionHost::new(BRAND, true);
    host.composer.draft = TextEdit::new("Add a test for the expired token");
    host.composer.failed("The instance did not answer");
    let rt = run_at(host, DESKTOP);
    assert!(has(&rt, "send-failed"));
    let input = find(&rt, "composer-input");
    assert!(
        rt.elements().iter().any(|e| e.path.starts_with(&input.path)
            && e.text.as_deref() == Some("Add a test for the expired token")),
        "the draft is still in the field"
    );
}

#[test]
fn the_dock_sits_above_the_keyboard_and_the_safe_area() {
    let base = run_at(SessionHost::sized(BRAND, false, PHONE), PHONE);
    let rest = find(&base, "composer-surface").rect;
    let mut host = SessionHost::sized(BRAND, false, PHONE);
    host.safe_area = [0.0, 0.0, 300.0, 0.0];
    let lifted = run_at(host, PHONE);
    let up = find(&lifted, "composer-surface").rect;
    assert!(
        up[1] + up[3] <= PHONE.1 - 300.0 + 0.5,
        "the composer is under the keyboard: {up:?}"
    );
    assert!(up[1] < rest[1]);
    let mut host = SessionHost::sized(BRAND, false, PHONE);
    host.safe_area = [0.0, 0.0, 34.0, 0.0];
    let safe = run_at(host, PHONE);
    let bottom = find(&safe, "composer-surface").rect;
    assert!(bottom[1] + bottom[3] <= PHONE.1 - 34.0 + 0.5);
}
