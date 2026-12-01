//! Headless tree tests for markdown: each block kind's role and name, links
//! as Tab stops that open through Rune's open-url, and the block's label.

// JSON: the accessibility tree is the toolkit's own JSON dump, walked as a
// tree.
use serde_json::Value;
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::pointer;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Key, KeyEvent, Runtime, col};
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

fn tab<S: 'static>(rt: &mut Runtime<S>) -> Option<String> {
    rt.key(KeyEvent::from(Key::Tab));
    settle(rt);
    rt.elements()
        .into_iter()
        .find(|e| e.focused)
        .and_then(|e| e.key)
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

fn named<'a>(v: &'a Value, name: &str) -> &'a Value {
    walk(v, &|n| field(n, "name") == Some(name))
        .unwrap_or_else(|| panic!("nothing named {name} in {v:#}"))
}

const SOURCE: &str = "# Title\n\nSome **bold**, *soft* and `code` with [the docs](https://example.com/docs) and [more](https://example.com/more).\n\n- one\n- two\n\n1. first\n\n> quoted\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n```rust\nfn main() {}\n```\n";

#[derive(Default)]
struct State {
    failed: Vec<String>,
}

fn view(_: &State, cx: &mut Cx<State>) -> El {
    let t = tokens(cx);
    col().child(
        Markdown::new("reply", SOURCE)
            .label("Assistant reply")
            .view(t, |s: &mut State, url| s.failed.push(url.to_owned())),
    )
}

fn role<'a>(v: &'a Value, role: &str) -> &'a Value {
    walk(v, &|n| field(n, "role") == Some(role)).unwrap_or_else(|| panic!("no {role} in {v:#}"))
}

#[test]
fn every_block_kind_has_its_role_in_both_schemes() {
    for dark in [false, true] {
        let rt = runtime(dark, State::default(), view);
        let tree = rt.accessibility_json();
        let reply = named(&tree, "Assistant reply");
        assert_eq!(field(role(reply, "heading"), "name"), Some("Title"));
        assert_eq!(field(role(reply, "link"), "name"), Some("the docs"));
        assert!(
            walk(reply, &|n| field(n, "role") == Some("list-item")
                && field(n, "name") == Some("two"))
            .is_some()
        );
        assert_eq!(
            field(role(role(reply, "blockquote"), "label"), "name"),
            Some("quoted")
        );
        assert_eq!(field(role(reply, "column-header"), "name"), Some("a"));
        assert_eq!(field(role(reply, "cell"), "name"), Some("1"));
        assert_eq!(
            field(role(role(reply, "code"), "label"), "name"),
            Some("fn main() {}")
        );
    }
}

#[test]
fn links_are_tab_stops_in_reading_order() {
    let mut rt = runtime(false, State::default(), view);
    assert_eq!(tab(&mut rt).as_deref(), Some("https://example.com/docs"));
    assert_eq!(tab(&mut rt).as_deref(), Some("https://example.com/more"));
}

#[test]
fn enter_on_a_link_asks_rune_to_open_it() {
    let mut rt = runtime(false, State::default(), view);
    rt.take_url_requests();
    assert_eq!(tab(&mut rt).as_deref(), Some("https://example.com/docs"));
    rt.key(KeyEvent::from(Key::Enter));
    settle(&mut rt);
    assert_eq!(rt.take_url_requests(), ["https://example.com/docs"]);
    assert!(rt.state.failed.is_empty());
}

fn selectable(_: &State, cx: &mut Cx<State>) -> El {
    let t = tokens(cx);
    col().child(
        Markdown::new(
            "prose",
            "A plain paragraph of prose that the reader can select.",
        )
        .selectable(true)
        .view(t, |_: &mut State, _| {}),
    )
}

fn cursor_at<S: 'static>(
    rt: &mut Runtime<S>,
    key: &str,
) -> systemprompt_ui_components::theme::rune::Cursor {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("{key} is not laid out"));
    rt.pointer_move(x, y);
    settle(rt);
    rt.cursor()
}

#[test]
fn a_link_shows_the_hand() {
    let mut rt = runtime(false, State::default(), view);
    assert_eq!(
        cursor_at(&mut rt, "https://example.com/docs"),
        pointer::LINK
    );
}

#[test]
fn selectable_prose_shows_the_i_beam() {
    let mut rt = runtime(false, State::default(), selectable);
    assert_eq!(cursor_at(&mut rt, "prose"), pointer::TEXT);
}
