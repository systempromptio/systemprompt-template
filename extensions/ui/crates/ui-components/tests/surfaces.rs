//! Headless tree tests for the surface and feedback components: each view is
//! built in Rune's in-process runtime, and the assertions read the
//! accessibility tree (role, name, states) and the element list (focus,
//! opacity), never pixels.

mod surfaces {
    pub mod card;
    pub mod craft;
    pub mod dialog;
    pub mod drawer;
    pub mod effects;
    pub mod empty_state;
    pub mod glass;
    pub mod grammar;
    pub mod indicators;
    pub mod layout;
    pub mod list_row;
    pub mod menu;
    pub mod native;
    pub mod palette;
    pub mod popover;
    pub mod scroll;
    pub mod skeleton;
    pub mod skeleton_rows;
    pub mod split;
    pub mod surface;
    pub mod toast;
    pub mod toast_queue;
    pub mod tooltip;
}

// JSON: the accessibility tree is the toolkit's JSON dump, walked as a tree.
use serde_json::Value;
use systemprompt_ui_components::theme::rune::{Cx, El, ElementInfo, Env, Key, KeyEvent, Runtime};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

pub const SIZE: (f32, f32) = (720.0, 540.0);
pub const STEP: f64 = 1.0 / 60.0;

pub fn tokens<S: 'static>(cx: &Cx<S>) -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(cx.system_dark())
}

pub fn tokens_static() -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(false)
}

pub fn runtime_in<S: 'static>(dark: bool, state: S, view: fn(&S, &mut Cx<S>) -> El) -> Runtime<S> {
    let mut rt = Runtime::new(state, view, SIZE, Env::new(dark, 2.0));
    rt.frame(0.0);
    rt
}

pub fn runtime<S: 'static>(state: S, view: fn(&S, &mut Cx<S>) -> El) -> Runtime<S> {
    runtime_in(false, state, view)
}

pub fn settle<S: 'static>(rt: &mut Runtime<S>) {
    for _ in 0..60 {
        rt.frame(STEP);
    }
}

pub fn key<S: 'static>(rt: &mut Runtime<S>, k: Key) {
    rt.key(KeyEvent::from(k));
    settle(rt);
}

pub fn click<S: 'static>(rt: &mut Runtime<S>, target: &str) {
    let (x, y) = rt
        .find(target)
        .unwrap_or_else(|| panic!("{target} is not laid out"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

pub fn click_named<S: 'static>(rt: &mut Runtime<S>, name: &str) {
    let tree = rt.accessibility_json();
    let target = by_name(&tree, name).unwrap_or_else(|| panic!("nothing named {name} in {tree:#}"));
    let b: Vec<f32> = target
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

pub fn element<S: 'static>(rt: &Runtime<S>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no element {key}"))
}

pub fn still<S: 'static>(rt: &mut Runtime<S>, key: &str) -> bool {
    let first = opacity(rt, key);
    (0..120).all(|_| {
        rt.frame(STEP);
        (opacity(rt, key) - first).abs() < 1e-3
    })
}

pub fn focused<S: 'static>(rt: &Runtime<S>) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|e| e.focused)
        .and_then(|e| e.key)
}

pub fn find<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    if v.get("key").and_then(Value::as_str) == Some(key) {
        return Some(v);
    }
    v.get("children")?
        .as_array()?
        .iter()
        .find_map(|c| find(c, key))
}

pub fn node<'a>(v: &'a Value, key: &str) -> &'a Value {
    find(v, key).unwrap_or_else(|| panic!("no node {key} in {v:#}"))
}

pub fn by_role<'a>(v: &'a Value, role: &str) -> Option<&'a Value> {
    if v.get("role").and_then(Value::as_str) == Some(role) {
        return Some(v);
    }
    v.get("children")?
        .as_array()?
        .iter()
        .find_map(|c| by_role(c, role))
}

pub fn by_name<'a>(v: &'a Value, name: &str) -> Option<&'a Value> {
    if v.get("name").and_then(Value::as_str) == Some(name) {
        return Some(v);
    }
    v.get("children")?
        .as_array()?
        .iter()
        .find_map(|c| by_name(c, name))
}

pub fn field<'a>(n: &'a Value, name: &str) -> Option<&'a str> {
    n.get(name).and_then(Value::as_str)
}

pub fn has(n: &Value, state: &str) -> bool {
    n.get("states")
        .and_then(Value::as_array)
        .is_some_and(|a| a.iter().any(|s| s == state))
}

pub fn busy<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.accessibility_tree()
        .nodes
        .iter()
        .find(|(_, n)| n.author_id() == Some(key))
        .is_some_and(|(_, n)| n.is_busy())
}

pub fn opacity<S: 'static>(rt: &Runtime<S>, key: &str) -> f32 {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .map_or_else(|| panic!("no element {key}"), |e| e.opacity)
}

pub fn focus_order<S: 'static>(rt: &mut Runtime<S>, stops: usize) -> Vec<String> {
    (0..stops)
        .map(|_| {
            key(rt, Key::Tab);
            focused(rt).unwrap_or_default()
        })
        .collect()
}
