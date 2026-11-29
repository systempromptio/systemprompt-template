//! Headless tree tests for the diff view: the file header with its status
//! and counts, added, removed and context lines, folded regions that expand,
//! collapsing a file, and the split layout.

// JSON: the accessibility tree is the toolkit's own JSON dump, walked as a
// tree.
use serde_json::Value;
use systemprompt_ui_components::diff::{
    DiffFile, DiffHunk, DiffLayout, DiffLineKind, DiffStatus, DiffView, State as Diff, diff_state,
    layout, set_layout,
};
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime, col};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

const SIZE: (f32, f32) = (720.0, 540.0);
const STEP: f64 = 1.0 / 60.0;

fn tokens<S: 'static>(cx: &Cx<S>) -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(cx.system_dark())
}

fn runtime<S: 'static>(dark: bool, state: S, view: fn(&S, &mut Cx<S>) -> El) -> Runtime<S> {
    let mut rt = Runtime::new(state, view, SIZE, Env::new(dark, 2.0));
    rt.frame(0.0);
    settle(&mut rt);
    rt
}

fn settle<S: 'static>(rt: &mut Runtime<S>) {
    for _ in 0..30 {
        rt.frame(STEP);
    }
}

fn walk<'a>(v: &'a Value, hit: &dyn Fn(&Value) -> bool) -> Option<&'a Value> {
    if hit(v) {
        return Some(v);
    }
    v.get("children")?
        .as_array()?
        .iter()
        .find_map(|c| walk(c, hit))
}

fn field<'a>(n: &'a Value, name: &str) -> Option<&'a str> {
    n.get(name).and_then(Value::as_str)
}

fn has(n: &Value, state: &str) -> bool {
    n.get("states")
        .and_then(Value::as_array)
        .is_some_and(|a| a.iter().any(|s| s == state))
}

fn named<'a>(v: &'a Value, name: &str) -> &'a Value {
    walk(v, &|n| field(n, "name") == Some(name))
        .unwrap_or_else(|| panic!("nothing named {name} in {v:#}"))
}

fn press_named<S: 'static>(rt: &mut Runtime<S>, name: &str) {
    let tree = rt.accessibility_json();
    let b: Vec<f32> = named(&tree, name)
        .get("bounds")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_f64)
                .map(|v| v as f32)
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(b.len(), 4, "{name} has no bounds");
    let (x, y) = (b[0] + b[2] / 2.0, b[1] + b[3] / 2.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

struct State {
    diff: Diff,
}

fn files() -> Vec<DiffFile> {
    let old: String = (1..=40).map(|i| format!("line {i}\n")).collect();
    let new = old.replace("line 20\n", "line twenty\n");
    vec![
        DiffFile::new("src/a.rs", DiffStatus::Modified).contents(old, new),
        DiffFile::new("src/new.rs", DiffStatus::Added).hunk(
            DiffHunk::new(0, 1)
                .line(DiffLineKind::Added, "pub fn one() {}")
                .line(DiffLineKind::Added, "pub fn two() {}"),
        ),
    ]
}

fn state(split: bool) -> State {
    let mode = if split {
        DiffLayout::Split
    } else {
        DiffLayout::Unified
    };
    State {
        diff: diff_state(&files(), mode),
    }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = tokens(cx);
    col()
        .w_full()
        .h_full()
        .child(DiffView::new("diff", "Changes").view(
            s,
            t,
            |s: &State| &s.diff,
            |s: &mut State| &mut s.diff,
        ))
}

fn top(rt: &Runtime<State>, name: &str) -> f64 {
    let tree = rt.accessibility_json();
    named(&tree, name)
        .get("bounds")
        .and_then(|b| b.get(1))
        .and_then(Value::as_f64)
        .unwrap_or_default()
}

#[test]
fn headers_and_lines_are_named_in_both_schemes() {
    for dark in [false, true] {
        let rt = runtime(dark, state(false), view);
        let tree = rt.accessibility_json();
        assert_eq!(
            field(named(&tree, "src/a.rs, 1 added, 1 removed"), "role"),
            Some("heading")
        );
        assert!(
            walk(&tree, &|n| field(n, "name")
                .is_some_and(|s| s.starts_with("src/new.rs")))
            .is_some(),
            "{tree:#}"
        );
        assert_eq!(
            field(named(&tree, "removed line 20: line 20"), "role"),
            Some("list-item")
        );
        assert_eq!(
            field(named(&tree, "added line 20: line twenty"), "role"),
            Some("list-item")
        );
        assert_eq!(
            field(named(&tree, "unchanged line 19: line 19"), "role"),
            Some("list-item")
        );
        assert!(has(named(&tree, "Collapse file"), "expanded"));
    }
}

#[test]
fn the_diff_is_named_and_each_collapse_toggle_is_a_tab_stop() {
    let rt = runtime(false, state(false), view);
    let tree = rt.accessibility_json();
    assert!(
        walk(&tree, &|n| field(n, "key") == Some("diff")
            && field(n, "name") == Some("Changes"))
        .is_some(),
        "{tree:#}"
    );
    for key in ["file0-toggle", "file1-toggle"] {
        assert!(
            rt.elements()
                .iter()
                .any(|e| e.key.as_deref() == Some(key) && e.focusable),
            "{key} takes no focus"
        );
    }
}

#[test]
fn a_folded_region_expands_when_pressed() {
    let mut rt = runtime(false, state(false), view);
    let tree = rt.accessibility_json();
    assert!(
        walk(&tree, &|n| field(n, "name")
            == Some("unchanged line 5: line 5"))
        .is_none()
    );
    press_named(&mut rt, "Show 16 hidden lines");
    let tree = rt.accessibility_json();
    assert!(
        walk(&tree, &|n| field(n, "name")
            == Some("unchanged line 5: line 5"))
        .is_some()
    );
}

#[test]
fn collapsing_a_file_hides_its_lines() {
    let mut rt = runtime(false, state(false), view);
    press_named(&mut rt, "Collapse file");
    let tree = rt.accessibility_json();
    let toggle = walk(&tree, &|n| field(n, "name") == Some("Expand file")).expect("expand control");
    assert!(!has(toggle, "expanded"), "{toggle:#}");
    assert!(
        walk(&tree, &|n| field(n, "name")
            == Some("removed line 20: line 20"))
        .is_none()
    );
}

#[test]
fn split_puts_the_removed_and_added_line_side_by_side() {
    let unified = runtime(false, state(false), view);
    assert!(
        top(&unified, "removed line 20: line 20") < top(&unified, "added line 20: line twenty")
    );
    let mut rt = runtime(false, state(true), view);
    assert_eq!(layout(&rt.state.diff), DiffLayout::Split);
    assert!(
        (top(&rt, "removed line 20: line 20") - top(&rt, "added line 20: line twenty")).abs() < 0.5
    );
    set_layout(&mut rt.state.diff, DiffLayout::Unified);
    assert_eq!(layout(&rt.state.diff), DiffLayout::Unified);
}
