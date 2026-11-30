//! The accessibility tree as the Swift shell builds VoiceOver elements from
//! it: a flat list in reading order, each item with its kind (which the shell
//! maps to `UIAccessibilityTraits`), label, value, hint, frame in view
//! points, states and the actions it supports.
//!
//! The source is `Runtime::accessibility_json`, Rune's public rendering of
//! its AccessKit tree with names resolved as AccessKit resolves them and
//! bounds in window points. Leaf controls (buttons, links, toggles, text
//! fields) are one item each and their content is not repeated; containers
//! contribute their children. An action goes back by the item's key through
//! `Runtime::accessibility_action`, the same path an AccessKit adapter uses;
//! an item without a key is activated by a tap at its centre.

use serde::Serialize;
use serde_json::Value;
use systemprompt_ui_components::theme::rune::Runtime;
use systemprompt_ui_components::theme::rune::accesskit::{Action, ActionData};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Button,
    Link,
    Header,
    Text,
    Image,
    TextField,
    SearchField,
    SecureField,
    Toggle,
    Adjustable,
}

impl Kind {
    fn of(role: &str, actions: &[&str]) -> Option<Self> {
        Some(match role {
            "button" | "default-button" | "menu-item" | "list-box-option" | "menu-list-option"
            | "tab" | "tree-item" => Self::Button,
            "link" => Self::Link,
            "heading" => Self::Header,
            "label" | "paragraph" => Self::Text,
            "image" => Self::Image,
            "text-input" | "multiline-text-input" | "editable-combo-box" | "terminal" => {
                Self::TextField
            },
            "search-input" => Self::SearchField,
            "password-input" => Self::SecureField,
            "check-box" | "switch" | "radio-button" | "menu-item-check-box" | "menu-item-radio" => {
                Self::Toggle
            },
            "slider" | "spin-button" => Self::Adjustable,
            _ if actions.contains(&"click") => Self::Button,
            _ if actions.contains(&"increment") => Self::Adjustable,
            _ => return None,
        })
    }

    const fn needs_name(self) -> bool {
        matches!(self, Self::Text | Self::Image | Self::Header)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub key: Option<String>,
    pub kind: Kind,
    pub label: String,
    pub value: Option<String>,
    pub hint: Option<String>,
    pub frame: [f64; 4],
    pub focused: bool,
    pub selected: bool,
    pub disabled: bool,
    pub checked: Option<bool>,
    pub actions: Vec<&'static str>,
}

const ACTIONS: [(&str, &str); 6] = [
    ("click", "activate"),
    ("focus", "focus"),
    ("increment", "increment"),
    ("decrement", "decrement"),
    ("set-value", "setValue"),
    ("scroll-into-view", "scrollIntoView"),
];

fn strs(v: &Value) -> Vec<&str> {
    v.as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

fn text(v: &Value, field: &str) -> Option<String> {
    v[field]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .map(str::to_owned)
}

fn item(v: &Value, kind: Kind, actions: &[&str]) -> Item {
    let states = strs(&v["states"]);
    let has = |s: &str| states.contains(&s);
    let frame = v["bounds"].as_array().map_or([0.0; 4], |b| {
        let at = |i: usize| b.get(i).and_then(Value::as_f64).unwrap_or(0.0);
        [at(0), at(1), at(2), at(3)]
    });
    Item {
        key: text(v, "key"),
        kind,
        label: text(v, "name").unwrap_or_default(),
        value: text(v, "value"),
        hint: text(v, "placeholder").or_else(|| text(v, "description")),
        frame,
        focused: has("focused"),
        selected: has("selected"),
        disabled: has("disabled"),
        checked: (has("checked") || has("unchecked")).then(|| has("checked")),
        actions: ACTIONS
            .iter()
            .filter(|(from, _)| actions.contains(from))
            .map(|(_, to)| *to)
            .collect(),
    }
}

fn walk(v: &Value, out: &mut Vec<Item>) {
    let role = v["role"].as_str().unwrap_or_default();
    let actions = strs(&v["actions"]);
    if let Some(kind) = Kind::of(role, &actions) {
        let named = text(v, "name").is_some();
        if named || !kind.needs_name() {
            out.push(item(v, kind, &actions));
        }
        return;
    }
    if let Some(children) = v["children"].as_array() {
        for child in children {
            walk(child, out);
        }
    }
}

/// The items of a tree rendered by `Runtime::accessibility_json`.
pub fn collect(tree: &Value) -> Vec<Item> {
    let mut out = Vec::new();
    walk(tree, &mut out);
    out
}

/// The last list sent to the shell and a generation that moves when it changes.
#[derive(Debug, Default)]
pub struct Snapshot {
    items: Vec<Item>,
    generation: u64,
}

#[derive(Serialize)]
struct Wire<'a> {
    generation: u64,
    items: &'a [Item],
}

impl Snapshot {
    /// Rebuilds the list from `rt`; true when it differs from the last one.
    pub fn refresh<S: 'static>(&mut self, rt: &Runtime<S>) -> bool {
        let items = collect(&rt.accessibility_json());
        if items == self.items && self.generation > 0 {
            return false;
        }
        self.items = items;
        self.generation += 1;
        true
    }

    pub fn items(&self) -> &[Item] {
        &self.items
    }

    pub fn json(&self) -> String {
        let wire = Wire {
            generation: self.generation,
            items: &self.items,
        };
        serde_json::to_string(&wire).unwrap_or_else(|_| String::from("{}"))
    }
}

/// What VoiceOver asks of an item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    Activate,
    Focus,
    Increment,
    Decrement,
    SetValue(String),
    ScrollIntoView,
}

/// Asks `rt` to do `act` to `item` at its next frame; false when nothing did.
pub fn perform<S: 'static>(rt: &mut Runtime<S>, item: &Item, act: Act) -> bool {
    let activate = act == Act::Activate;
    let (action, data) = match act {
        Act::Activate if item.actions.contains(&"activate") => (Action::Click, None),
        Act::Activate | Act::Focus => (Action::Focus, None),
        Act::Increment => (Action::Increment, None),
        Act::Decrement => (Action::Decrement, None),
        Act::SetValue(value) => (Action::SetValue, Some(ActionData::Value(value.into()))),
        Act::ScrollIntoView => (Action::ScrollIntoView, None),
    };
    let done = item
        .key
        .as_deref()
        .is_some_and(|key| rt.accessibility_action(key, action, data));
    if done || !activate {
        return done;
    }
    let [x, y, w, h] = item.frame;
    let (cx, cy) = ((x + w / 2.0) as f32, (y + h / 2.0) as f32);
    rt.pointer_down(cx, cy);
    rt.pointer_up(cx, cy);
    true
}
