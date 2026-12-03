//! Headless tree tests for the code block: role, name, the copy button's
//! states, the copy itself and focus, read from the accessibility tree.
#![cfg(test)]

// JSON: the accessibility tree is the toolkit's own JSON dump, walked as a
// tree.
use serde_json::Value;
use systemprompt_ui_components::code::CodeBlock;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::{
    Cx, El, Env, Key, KeyEvent, Runtime, clipboard, col,
};
use systemprompt_ui_tour::probe::{field, has_state, scheme_tokens, walk};

const SIZE: (f32, f32) = (720.0, 540.0);
const STEP: f64 = 1.0 / 60.0;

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

fn tab<S: 'static>(rt: &mut Runtime<S>) -> Option<String> {
    rt.key(KeyEvent::from(Key::Tab));
    settle(rt);
    rt.elements()
        .into_iter()
        .find(|e| e.focused)
        .and_then(|e| e.key)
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

#[derive(Default)]
struct State {
    copied: bool,
    copies: u32,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = scheme_tokens(cx);
    let mark = |s: &mut State| {
        s.copied = true;
        s.copies += 1;
    };
    col()
        .child(
            CodeBlock::new("rust", "fn main() {\n    println!(\"hi\");\n}")
                .language("rust")
                .copied(s.copied)
                .view(t, mark),
        )
        .child(
            CodeBlock::new("plain", "output")
                .copy_disabled(true)
                .view(t, mark),
        )
}

#[test]
fn a_block_is_a_named_group_with_its_source_in_both_schemes() {
    for dark in [false, true] {
        let rt = runtime(dark, State::default(), view);
        let tree = rt.accessibility_json();
        let block = named(&tree, "rust code");
        assert_eq!(field(block, "role"), Some("group"));
        assert!(walk(block, &|n| field(n, "role") == Some("scroll-view")).is_some());
        assert!(
            walk(block, &|n| field(n, "name")
                == Some("fn main() {\n    println!(\"hi\");\n}"))
            .is_some(),
            "{block:#}"
        );
        assert_eq!(
            field(named(&tree, "Code"), "role"),
            Some("group"),
            "no language: a plain name"
        );
    }
}

#[test]
fn the_copy_button_exposes_rest_copied_and_disabled() {
    let mut rt = runtime(false, State::default(), view);
    let tree = rt.accessibility_json();
    let copy = walk(&tree, &|n| field(n, "key") == Some("rust-copy")).expect("copy button");
    assert_eq!(field(copy, "role"), Some("button"));
    assert_eq!(field(copy, "name"), Some("Copy code"));
    assert!(has_state(copy, "unchecked"));
    let off = walk(&tree, &|n| field(n, "key") == Some("plain-copy")).expect("disabled copy");
    assert!(has_state(off, "disabled"), "{off:#}");

    let board = clipboard::memory();
    rt.use_clipboard(&board);
    press_named(&mut rt, "Copy code");
    assert_eq!(rt.state.copies, 1);
    assert_eq!(
        board.text().map(|t| t.to_string()).as_deref(),
        Some("fn main() {\n    println!(\"hi\");\n}")
    );
    let tree = rt.accessibility_json();
    let done = named(&tree, "Copied");
    assert!(has_state(done, "checked"), "{done:#}");
}

#[test]
fn a_disabled_copy_does_nothing_and_is_not_a_tab_stop() {
    let mut rt = runtime(false, State::default(), view);
    let (x, y) = rt.find("plain-copy").expect("disabled copy is laid out");
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    assert_eq!(rt.state.copies, 0);
    assert_eq!(tab(&mut rt).as_deref(), Some("rust-copy"));
    assert_eq!(
        tab(&mut rt).as_deref(),
        Some("rust-copy"),
        "the only stop wraps to itself"
    );
}

const LONG: &str = "let a_rather_long_name = some_function(with_many, arguments, that_run, well_past, the_width, of_the_block, at_this_size, and_more, and_more_again);";

fn wraps(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    col()
        .child(
            CodeBlock::new("wrapped", LONG)
                .wrap(true)
                .view(t, |(): &mut ()| {}),
        )
        .child(
            CodeBlock::new("unwrapped", LONG)
                .wrap(false)
                .view(t, |(): &mut ()| {}),
        )
}

fn rect(rt: &Runtime<()>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("nothing keyed {key}"))
        .rect
}

#[test]
fn a_wrapped_block_fits_its_width_and_an_unwrapped_one_scrolls_sideways() {
    let rt = runtime(false, (), wraps);
    let block = rect(&rt, "wrapped");
    let lines = rect(&rt, "wrapped-source");
    assert!(
        lines[2] <= block[2] + 0.5,
        "wrapped lines run past the block"
    );
    let block = rect(&rt, "unwrapped");
    let line = rect(&rt, "unwrapped-source");
    assert!(line[2] > block[2], "an unwrapped line wraps");
    assert!(
        line[3] < rect(&rt, "wrapped-source")[3],
        "an unwrapped line takes rows"
    );
    assert_eq!(
        scroll_views(&rt.accessibility_json()),
        1,
        "only the unwrapped block scrolls"
    );
}

fn scroll_views(v: &Value) -> usize {
    let own = usize::from(field(v, "role") == Some("scroll-view"));
    own + v
        .get("children")
        .and_then(Value::as_array)
        .map_or(0, |c| c.iter().map(scroll_views).sum())
}

#[test]
fn the_block_names_itself_in_the_locale() {
    let block = CodeBlock::new("rust", "fn main() {}").language("rust");
    assert_eq!(block.label(), "rust code");
    assert_eq!(block.clone().locale(Locale::Es).label(), "C\u{f3}digo rust");
    assert_eq!(
        CodeBlock::new("plain", "x").locale(Locale::Nl).label(),
        "Code"
    );
}
