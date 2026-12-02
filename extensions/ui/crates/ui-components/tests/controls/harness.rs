// JSON: the accessibility tree is the toolkit's own JSON dump, walked as a tree
// here.
#![expect(clippy::panic, reason = "a test helper fails by panicking")]
use serde_json::Value;
use systemprompt_ui_components::theme::rune::{
    Cx, El, ElementInfo, Env, Key, KeyEvent, Mods, Runtime,
};
use systemprompt_ui_components::theme::{Tokens, current};

const VIEWPORT: (f32, f32) = (640.0, 480.0);
const STEP: f64 = 1.0 / 60.0;
const SETTLE_FRAMES: usize = 90;

pub(crate) type View<S> = fn(&S, &mut Cx<S>) -> El;

pub(crate) fn tokens<S>(cx: &Cx<S>) -> &'static Tokens {
    current().tokens(cx.system_dark())
}

pub(crate) struct Harness<S: 'static> {
    pub rt: Runtime<S>,
}

impl<S: 'static> Harness<S> {
    pub(crate) fn new(state: S, view: View<S>, dark: bool) -> Self {
        Self::build(state, view, dark, false)
    }

    pub(crate) fn reduced_motion(state: S, view: View<S>) -> Self {
        Self::build(state, view, false, true)
    }

    fn build(state: S, view: View<S>, dark: bool, reduced: bool) -> Self {
        let mut rt = Runtime::new(state, view, VIEWPORT, Env::new(dark, 2.0));
        rt.set_tab_visits_controls(true);
        rt.set_system_reduced_motion(reduced);
        rt.frame(0.0);
        let mut h = Self { rt };
        h.settle();
        h
    }

    pub(crate) fn step(&mut self) {
        self.rt.frame(STEP);
    }

    pub(crate) fn settle(&mut self) {
        for _ in 0..SETTLE_FRAMES {
            self.step();
        }
    }

    pub(crate) fn tree(&self) -> Value {
        self.rt.accessibility_json()
    }

    pub(crate) fn node(&self, key: &str) -> Value {
        let tree = self.tree();
        find(&tree, key)
            .cloned()
            .unwrap_or_else(|| panic!("no node {key} in {tree:#}"))
    }

    pub(crate) fn has_node(&self, key: &str) -> bool {
        find(&self.tree(), key).is_some()
    }

    fn element(&self, key: &str) -> ElementInfo {
        self.rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
            .unwrap_or_else(|| panic!("no element {key}"))
    }

    pub(crate) fn has_element(&self, key: &str) -> bool {
        self.rt
            .elements()
            .iter()
            .any(|e| e.key.as_deref() == Some(key))
    }

    pub(crate) fn click(&mut self, key: &str) {
        let (x, y) = self
            .rt
            .find(key)
            .unwrap_or_else(|| panic!("{key} is not laid out"));
        self.rt.pointer_down(x, y);
        self.rt.pointer_up(x, y);
        self.step();
    }

    pub(crate) fn hover(&mut self, key: &str) {
        let (x, y) = self
            .rt
            .find(key)
            .unwrap_or_else(|| panic!("{key} is not laid out"));
        self.rt.pointer_move(x, y);
        self.settle();
    }

    // Why: a control whose row is wider than its drawn part lights only the
    // part (a checkbox's box, a switch's track), so the pointer goes there.
    pub(crate) fn hover_part(&mut self, key: &str, part: &str) {
        let root = self.element(key).path;
        let rect = self
            .rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(part) && e.path.starts_with(&root))
            .unwrap_or_else(|| panic!("no {part} under {key}"))
            .rect;
        self.rt
            .pointer_move(rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
        self.settle();
    }

    pub(crate) fn space(&mut self) {
        self.press(Key::Text(" ".to_owned()));
    }

    pub(crate) fn press(&mut self, key: Key) {
        self.rt.key(KeyEvent {
            key,
            mods: Mods::default(),
        });
        self.step();
    }

    pub(crate) fn tab(&mut self) {
        self.press(Key::Tab);
    }

    fn focused(&self) -> Option<ElementInfo> {
        self.rt.elements().into_iter().find(|e| e.focused)
    }

    // Why: focus can sit on an inner part (a field's editor), so a control
    // holds focus when the focused element is it or inside it.
    pub(crate) fn focus_within(&self, key: &str) -> bool {
        let root = self.element(key).path;
        self.focused()
            .is_some_and(|e| e.path == root || e.path.starts_with(&format!("{root}/")))
    }

    pub(crate) fn focus_visible(&self, key: &str) -> bool {
        self.focus_within(key) && self.focused().is_some_and(|e| e.focus_visible)
    }

    // Why: which of `controls` holds focus after each Tab, in order; an empty
    // entry when focus is on none of them.
    pub(crate) fn focus_order(&mut self, controls: &[&str], presses: usize) -> Vec<String> {
        (0..presses)
            .map(|_| {
                self.tab();
                controls
                    .iter()
                    .find(|k| self.focus_within(k))
                    .map_or_else(String::new, |k| (*k).to_owned())
            })
            .collect()
    }

    pub(crate) fn hovered(&self, key: &str) -> bool {
        self.rt
            .elements()
            .iter()
            .filter(|e| {
                e.key.as_deref() == Some(key) || e.path.starts_with(&self.element(key).path)
            })
            .any(|e| e.hover > 0.0)
    }

    pub(crate) fn moving(&self, key: &str) -> bool {
        self.element(key).moving
    }

    pub(crate) fn busy(&self, key: &str) -> bool {
        self.rt
            .accessibility_tree()
            .nodes
            .iter()
            .any(|(_, n)| n.author_id() == Some(key) && n.is_busy())
    }
}

fn find<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    if v.get("key").and_then(Value::as_str) == Some(key) {
        return Some(v);
    }
    v.get("children")?
        .as_array()?
        .iter()
        .find_map(|c| find(c, key))
}

fn strings<'a>(n: &'a Value, field: &str) -> Vec<&'a str> {
    n.get(field)
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |a| a.iter().filter_map(Value::as_str).collect())
}

pub(crate) fn role(n: &Value) -> &str {
    n.get("role").and_then(Value::as_str).unwrap_or_default()
}

pub(crate) fn name(n: &Value) -> &str {
    n.get("name").and_then(Value::as_str).unwrap_or_default()
}

pub(crate) fn text<'a>(n: &'a Value, field: &str) -> Option<&'a str> {
    n.get(field).and_then(Value::as_str)
}

pub(crate) fn has_state(n: &Value, state: &str) -> bool {
    strings(n, "states").contains(&state)
}

pub(crate) fn can_click(n: &Value) -> bool {
    strings(n, "actions").contains(&"click")
}

pub(crate) fn children_with_role<'a>(n: &'a Value, wanted: &str) -> Vec<&'a Value> {
    let mut out = Vec::new();
    collect(n, wanted, &mut out);
    out
}

fn collect<'a>(n: &'a Value, wanted: &str, out: &mut Vec<&'a Value>) {
    for c in n
        .get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if role(c) == wanted {
            out.push(c);
        }
        collect(c, wanted, out);
    }
}
