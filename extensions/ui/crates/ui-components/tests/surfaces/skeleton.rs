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

fn sheen_x(rt: &systemprompt_ui_components::theme::rune::Runtime<()>) -> f32 {
    crate::element(rt, "sheen").rect[0]
}

#[test]
fn reduced_motion_holds_the_sweep_still() {
    let mut rt = runtime((), view);
    rt.set_system_reduced_motion(true);
    settle(&mut rt);
    let first = sheen_x(&rt);
    for _ in 0..60 {
        rt.frame(crate::STEP);
        assert!(
            (sheen_x(&rt) - first).abs() < 1e-3,
            "the sweep moved under reduced motion"
        );
    }
}

#[test]
fn without_reduced_motion_a_highlight_sweeps_the_bars() {
    let mut rt = runtime((), view);
    let first = sheen_x(&rt);
    let moved = (0..60).any(|_| {
        rt.frame(crate::STEP);
        (sheen_x(&rt) - first).abs() > 1.0
    });
    assert!(moved, "the sweep stood still");
}
