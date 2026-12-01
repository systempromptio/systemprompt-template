use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::{ProgressBar, Spinner, StatusDot};
use systemprompt_ui_components::theme::rune::{Cx, El, col};

use crate::{busy, field, node, opacity, runtime, scheme_tokens, settle, still};

fn view(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    col()
        .child(
            Spinner::new()
                .label("Loading sessions")
                .build(t)
                .key("spinner"),
        )
        .child(
            ProgressBar::new("upload")
                .fraction(0.25)
                .label("Uploading")
                .build(t),
        )
        .child(ProgressBar::new("pending").label("Waiting").build(t))
        .child(StatusDot::new("online", Tone::Success, "Connected").build(t))
        .child(
            StatusDot::new("syncing", Tone::Info, "Syncing")
                .pulse(true)
                .build(t),
        )
}

#[test]
fn spinner_and_progress_are_named_progress_bars() {
    let rt = runtime((), view);
    let tree = rt.accessibility_json();
    let spinner = node(&tree, "spinner");
    assert_eq!(
        field(spinner, "role"),
        Some("progress-indicator"),
        "{spinner:#}"
    );
    assert_eq!(field(spinner, "name"), Some("Loading sessions"));
    assert!(busy(&rt, "spinner"));
    let upload = node(&tree, "upload");
    assert_eq!(field(upload, "name"), Some("Uploading"));
    assert!(!busy(&rt, "upload"), "a determinate bar is not busy");
    assert!(busy(&rt, "pending"), "an indeterminate bar is busy");
}

#[test]
fn a_status_dot_names_its_status_and_pulses_only_while_live() {
    let mut rt = runtime((), view);
    let tree = rt.accessibility_json();
    assert_eq!(field(node(&tree, "online"), "name"), Some("Connected"));
    assert_eq!(field(node(&tree, "syncing"), "role"), Some("status"));
    assert!(busy(&rt, "syncing"));
    assert!(!busy(&rt, "online"));
    let seen: Vec<(f32, f32)> = (0..120)
        .map(|_| {
            rt.frame(crate::STEP);
            (opacity(&rt, "syncing"), opacity(&rt, "online"))
        })
        .collect();
    assert!(
        seen.iter().any(|(live, _)| *live < 0.99),
        "the pulse dims: {seen:?}"
    );
    assert!(
        seen.iter().all(|(_, idle)| (idle - 1.0).abs() < 1e-3),
        "an idle dot holds still"
    );
}

#[test]
fn reduced_motion_holds_the_pulse_still() {
    let mut rt = runtime((), view);
    rt.set_system_reduced_motion(true);
    settle(&mut rt);
    assert!(still(&mut rt, "syncing"), "no pulse under reduced motion");
}
