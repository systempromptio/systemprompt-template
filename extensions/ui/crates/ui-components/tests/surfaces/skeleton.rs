use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::rune::{Cx, El, col};

use crate::{busy, field, node, opacity, runtime, settle, still, tokens};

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

#[test]
fn reduced_motion_holds_the_skeleton_still() {
    let mut rt = runtime((), view);
    rt.set_system_reduced_motion(true);
    settle(&mut rt);
    assert!(still(&mut rt, "loading"), "no pulse under reduced motion");
}

#[test]
fn without_reduced_motion_the_skeleton_pulses() {
    let mut rt = runtime((), view);
    let seen: Vec<f32> = (0..120)
        .map(|_| {
            rt.frame(crate::STEP);
            opacity(&rt, "loading")
        })
        .collect();
    assert!(seen.iter().any(|o| *o < 0.99), "{seen:?}");
}
