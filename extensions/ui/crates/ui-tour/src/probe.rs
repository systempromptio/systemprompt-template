//! Reading a runtime the way a test does:
//!
//! an element by key, whether one is drawn, the checks every state takes
//! (labels, focus in reading order, touch targets, nothing moving on the first
//! frame), the brand's tokens, and the accessibility tree's nodes and their
//! states.
//!
//! Beside `capture`, which drives a subject; this only reads one.

// JSON: the accessibility tree is the toolkit's own JSON dump.
use serde_json::Value;
use systemprompt_ui_components::theme::rune::{Cx, ElementInfo, Runtime};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

pub const TOUCH: f32 = 44.0;

#[must_use]
pub fn tokens(brand: Embedded, dark: bool) -> &'static Tokens {
    UiTheme::embedded(brand).tokens(dark)
}

#[must_use]
pub fn scheme_tokens<S: 'static>(cx: &Cx<S>) -> &'static Tokens {
    tokens(Embedded::Systemprompt, cx.system_dark())
}

pub fn matrix() -> impl Iterator<Item = (Embedded, bool)> {
    Embedded::ALL
        .into_iter()
        .flat_map(|brand| [(brand, false), (brand, true)])
}

#[must_use]
#[expect(
    clippy::panic,
    reason = "a test helper: a key the tree lacks fails the test that asked for it"
)]
pub fn find<S: 'static>(rt: &Runtime<S>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("no element keyed {key}"))
}

#[must_use]
pub fn has<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

#[must_use]
pub fn keys_with<S: 'static>(rt: &Runtime<S>, prefix: &str) -> Vec<String> {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| e.key)
        .filter(|k| k.starts_with(prefix))
        .collect()
}

fn stops<S: 'static>(rt: &Runtime<S>) -> impl Iterator<Item = ElementInfo> {
    rt.elements()
        .into_iter()
        .filter(|e| e.focusable && !e.exiting)
}

pub fn assert_labelled<S: 'static>(rt: &Runtime<S>) {
    for e in stops(rt) {
        assert!(!e.role.is_empty(), "{:?} at {} has no role", e.key, e.path);
        assert!(
            e.label.as_deref().is_some_and(|l| !l.is_empty()),
            "{:?} ({}) at {} has no label",
            e.key,
            e.role,
            e.path
        );
    }
}

pub fn assert_focus_in_visual_order<S: 'static>(rt: &Runtime<S>) {
    let laid_out: Vec<ElementInfo> = stops(rt)
        .filter(|e| e.rect[2] > 0.0 && e.visible[3] > 0.0)
        .collect();
    for pair in laid_out.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let same_line = (a.rect[1] - b.rect[1]).abs() < a.rect[3].min(b.rect[3]) / 2.0;
        let next_column = b.rect[0] >= a.rect[0] + a.rect[2];
        let in_order = if same_line {
            a.rect[0] <= b.rect[0]
        } else {
            next_column || a.rect[1] < b.rect[1]
        };
        assert!(
            in_order,
            "focus goes from {:?} to {:?} against the reading order",
            a.key, b.key
        );
    }
}

pub fn assert_touch<S: 'static>(rt: &Runtime<S>) {
    for e in stops(rt) {
        if e.role == "textbox" || e.role == "heading" || e.rect[3] == 0.0 {
            continue;
        }
        assert!(
            e.rect[3] + 0.5 >= TOUCH,
            "{:?} ({}) is {} tall",
            e.key,
            e.role,
            e.rect[3]
        );
    }
}

pub fn assert_still<S: 'static>(rt: &Runtime<S>) {
    let moving: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|e| {
            e.moving
                && e.loop_phase.is_none()
                && !e.path.contains("/sheen")
                && !e.path.contains("ambient-wash")
        })
        .map(|e| e.path)
        .collect();
    assert!(moving.is_empty(), "moving on the first frame: {moving:?}");
}

#[must_use]
pub fn walk<'a>(v: &'a Value, hit: &dyn Fn(&Value) -> bool) -> Option<&'a Value> {
    if hit(v) {
        return Some(v);
    }
    v.get("children")?
        .as_array()?
        .iter()
        .find_map(|c| walk(c, hit))
}

#[must_use]
pub fn keyed_node<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    walk(v, &|n| field(n, "key") == Some(key))
}

#[must_use]
#[expect(clippy::panic, reason = "a test reads a node it expects")]
pub fn node<'a>(v: &'a Value, key: &str) -> &'a Value {
    keyed_node(v, key).unwrap_or_else(|| panic!("no node {key} in {v:#}"))
}

#[must_use]
pub fn by_role<'a>(v: &'a Value, role: &str) -> Option<&'a Value> {
    walk(v, &|n| field(n, "role") == Some(role))
}

#[must_use]
pub fn by_name<'a>(v: &'a Value, name: &str) -> Option<&'a Value> {
    walk(v, &|n| field(n, "name") == Some(name))
}

#[must_use]
pub fn name(n: &Value) -> &str {
    field(n, "name").unwrap_or_default()
}

#[must_use]
pub fn names_of(v: &Value, role: &str) -> Vec<String> {
    let mut out = Vec::new();
    gather(v, role, &mut out);
    out
}

fn gather(v: &Value, role: &str, out: &mut Vec<String>) {
    if field(v, "role") == Some(role) {
        out.push(name(v).to_owned());
    }
    for c in v
        .get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        gather(c, role, out);
    }
}

#[must_use]
pub fn field<'a>(n: &'a Value, name: &str) -> Option<&'a str> {
    n.get(name).and_then(Value::as_str)
}

#[must_use]
pub fn has_state(n: &Value, state: &str) -> bool {
    n.get("states")
        .and_then(Value::as_array)
        .is_some_and(|a| a.iter().any(|s| s == state))
}
