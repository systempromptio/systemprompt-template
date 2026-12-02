//! The headless runtime the unit tests of the kit's own views drive: a view
//! built in Rune's in-process runtime, read back through the accessibility
//! tree and the element list, never pixels.

use serde_json::Value;

use crate::theme::rune::{Cx, El, ElementInfo, Env, Key, KeyEvent, Mods, Runtime};
use crate::theme::{Embedded, Tokens, UiTheme};

pub(crate) const SIZE: (f32, f32) = (720.0, 540.0);
const STEP: f64 = 1.0 / 60.0;

pub(crate) fn tokens() -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(false)
}

pub(crate) fn runtime<S: 'static>(state: S, view: fn(&S, &mut Cx<S>) -> El) -> Runtime<S> {
    let mut rt = Runtime::new(state, view, SIZE, Env::new(false, 2.0));
    rt.frame(0.0);
    rt
}

pub(crate) fn settle<S: 'static>(rt: &mut Runtime<S>) {
    for _ in 0..60 {
        rt.frame(STEP);
    }
}

pub(crate) fn key<S: 'static>(rt: &mut Runtime<S>, k: Key) {
    rt.key(KeyEvent::from(k));
    settle(rt);
}

pub(crate) fn alt<S: 'static>(rt: &mut Runtime<S>, k: Key) {
    let mods = Mods {
        alt: true,
        ..Mods::default()
    };
    rt.key(KeyEvent { key: k, mods });
    settle(rt);
}

pub(crate) fn click<S: 'static>(rt: &mut Runtime<S>, target: &str) {
    let (x, y) = rt
        .find(target)
        .unwrap_or_else(|| panic!("{target} is not laid out"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

pub(crate) fn drag<S: 'static>(
    rt: &mut Runtime<S>,
    target: &str,
    by: (f32, f32),
    release: bool,
) -> (f32, f32) {
    let (x, y) = rt
        .find(target)
        .unwrap_or_else(|| panic!("{target} is not laid out"));
    rt.pointer_down(x, y);
    let steps = 8;
    for i in 1..=steps {
        let f = i as f32 / steps as f32;
        rt.pointer_move(by.0.mul_add(f, x), by.1.mul_add(f, y));
        rt.frame(STEP);
    }
    if release {
        rt.pointer_up(x + by.0, y + by.1);
    }
    settle(rt);
    (x + by.0, y + by.1)
}

pub(crate) fn busy<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.accessibility_tree()
        .nodes
        .iter()
        .find(|(_, n)| n.author_id() == Some(key))
        .is_some_and(|(_, n)| n.is_busy())
}

pub(crate) fn click_named<S: 'static>(rt: &mut Runtime<S>, name: &str) {
    let tree = rt.accessibility_json();
    let target = by_name(&tree, name).unwrap_or_else(|| panic!("nothing named {name}"));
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

pub(crate) fn focus<S: 'static>(rt: &mut Runtime<S>, target: &str) {
    for _ in 0..40 {
        if focused(rt).as_deref() == Some(target) {
            return;
        }
        key(rt, Key::Tab);
    }
    panic!("tab never reaches {target}");
}

pub(crate) fn focused<S: 'static>(rt: &Runtime<S>) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|e| e.focused)
        .and_then(|e| e.key)
}

pub(crate) fn element<S: 'static>(rt: &Runtime<S>, key: &str) -> Option<ElementInfo> {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
}

pub(crate) fn find<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    if v.get("key").and_then(Value::as_str) == Some(key) {
        return Some(v);
    }
    v.get("children")?
        .as_array()?
        .iter()
        .find_map(|c| find(c, key))
}

pub(crate) fn node<'a>(v: &'a Value, key: &str) -> &'a Value {
    find(v, key).unwrap_or_else(|| panic!("no node {key} in {v:#}"))
}

pub(crate) fn by_name<'a>(v: &'a Value, name: &str) -> Option<&'a Value> {
    if v.get("name").and_then(Value::as_str) == Some(name) {
        return Some(v);
    }
    v.get("children")?
        .as_array()?
        .iter()
        .find_map(|c| by_name(c, name))
}

pub(crate) fn field<'a>(n: &'a Value, name: &str) -> Option<&'a str> {
    n.get(name).and_then(Value::as_str)
}

pub(crate) fn has(n: &Value, state: &str) -> bool {
    n.get("states")
        .and_then(Value::as_array)
        .is_some_and(|a| a.iter().any(|s| s == state))
}
