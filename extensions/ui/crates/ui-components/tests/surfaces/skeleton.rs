use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::rune::{Cx, El, col};

use crate::{busy, field, node, runtime, scheme_tokens, settle};

fn view(_: &(), cx: &mut Cx<()>) -> El {
    col().child(
        Skeleton::new("loading", "Loading sessions")
            .lines(3)
            .build(scheme_tokens(cx)),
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
        crate::keyed_node(&tree, "line-0").is_none(),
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

// Why: a skeleton is still from its first frame: it is not a running
// indicator, and a pulse on every loading row would be many of them.
#[test]
fn the_placeholder_never_animates() {
    let rt = runtime((), view);
    assert!(
        rt.elements().iter().all(|e| !e.moving),
        "the skeleton moves on its first frame"
    );
    let mut rt = runtime((), view);
    assert!(
        crate::still(&mut rt, "loading"),
        "the placeholder's opacity changed"
    );
}
