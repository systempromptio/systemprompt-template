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

fn clamped(rect: [f32; 4], to: [f32; 4]) -> [f32; 4] {
    let clamp = |at: f32, low: f32, span: f32| at.clamp(low, low + span);
    let [x, y, w, h] = rect;
    let (left, top) = (clamp(x, to[0], to[2]), clamp(y, to[1], to[3]));
    let (right, bottom) = (clamp(x + w, to[0], to[2]), clamp(y + h, to[1], to[3]));
    [left, top, right - left, bottom - top]
}

// Why: a stop is seen where the boxes that hold it show it: one scrolled
// out of a scroller sits at that scroller's edge, not at the place its
// content was laid out at, under whatever is pinned below the scroller.
// The boxes are the ancestors the two stops do not share, outermost
// first, each seen inside the one before it.
fn seen(all: &[ElementInfo], stop: &ElementInfo, other: &ElementInfo) -> [f32; 4] {
    let inside = |path: &str, holder: &ElementInfo| {
        path.strip_prefix(holder.path.as_str())
            .is_some_and(|rest| rest.starts_with('/'))
    };
    let mut holders: Vec<&ElementInfo> = all
        .iter()
        .filter(|e| !e.exiting && inside(&stop.path, e) && !inside(&other.path, e))
        .collect();
    holders.sort_by_key(|e| e.path.len());
    let bounds = holders
        .iter()
        .fold(None, |bounds: Option<[f32; 4]>, holder| {
            Some(bounds.map_or(holder.rect, |outer| clamped(holder.rect, outer)))
        });
    bounds.map_or(stop.rect, |outer| clamped(stop.rect, outer))
}

fn in_reading_order(a: [f32; 4], b: [f32; 4]) -> bool {
    let same_line = (a[1] - b[1]).abs() < a[3].min(b[3]) / 2.0;
    let next_column = b[0] >= a[0] + a[2];
    if same_line {
        a[0] <= b[0]
    } else {
        next_column || a[1] < b[1]
    }
}

// Why: two stops are in order as laid out, or as seen: the second reading
// only ever admits a pair the first refuses over a stop scrolled away.
pub fn assert_focus_in_visual_order<S: 'static>(rt: &Runtime<S>) {
    let all = rt.elements();
    let laid_out: Vec<ElementInfo> = stops(rt)
        .filter(|e| e.rect[2] > 0.0 && e.visible[3] > 0.0)
        .collect();
    for pair in laid_out.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        assert!(
            in_reading_order(a.rect, b.rect)
                || in_reading_order(seen(&all, a, b), seen(&all, b, a)),
            "focus goes from {:?} to {:?} against the reading order",
            a.key,
            b.key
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
