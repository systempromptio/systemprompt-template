use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::rune::{Cx, El, col};

use crate::{busy, field, node, runtime, settle, tokens};

fn view(_: &(), cx: &mut Cx<()>) -> El {
    col().child(
        Skeleton::new("loading", "Loading sessions")
            .lines(3)
            .build(tokens(cx)),
    )
}

#[test]
fn a_skeleton_is_a_busy_named_status_with_hidden_lines() {
    let rt = runtime((), view);
    let tree = rt.accessibility_json();
    let loading = node(&tree, "loading");
    assert_eq!(field(loading, "role"), Some("status"), "{loading:#}");
    assert_eq!(field(loading, "name"), Some("Loading sessions"));
    assert!(busy(&rt, "loading"));
    assert!(
        crate::find(&tree, "line-0").is_none(),
        "the lines are not read out"
    );
    assert_eq!(
        rt.elements()
            .iter()
            .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with("line-")))
            .count(),
        3
    );
}

fn rects(rt: &systemprompt_ui_components::theme::rune::Runtime<()>) -> Vec<[f32; 4]> {
    rt.elements().iter().map(|e| e.rect).collect()
}

#[test]
fn nothing_in_a_skeleton_travels() {
    let mut rt = runtime((), view);
    settle(&mut rt);
    let first = rects(&rt);
    for _ in 0..60 {
        rt.frame(crate::STEP);
        assert_eq!(rects(&rt), first, "a part of the skeleton moved");
    }
}

#[test]
fn without_reduced_motion_the_placeholder_pulses() {
    let mut rt = runtime((), view);
    let first = crate::opacity(&rt, "loading");
    let breathed = (0..120).any(|_| {
        rt.frame(crate::STEP);
        (crate::opacity(&rt, "loading") - first).abs() > 0.05
    });
    assert!(breathed, "the placeholder stood still");
}

#[test]
fn reduced_motion_holds_the_pulse_still() {
    let mut rt = runtime((), view);
    rt.set_system_reduced_motion(true);
    settle(&mut rt);
    let first = crate::opacity(&rt, "loading");
    for _ in 0..60 {
        rt.frame(crate::STEP);
        assert!(
            (crate::opacity(&rt, "loading") - first).abs() < 1e-3,
            "the pulse ran under reduced motion"
        );
    }
}
