//! F0 spike: a small settings form whose accessibility tree is asserted headlessly.
//! `cargo run -p spike-a11y` opens the window for Orca, Narrator or VoiceOver to read;
//! `-- --tree tree.json` writes the same tree without a window (under "accessibility").

#![forbid(unsafe_code)]

use rune::tok::{self, type_};
use rune::{AppSpec, Cx, El, TextEdit, col, el, row, text, text_input};

pub struct State {
    pub notify: bool,
    pub name: TextEdit,
    pub saved: u32,
}

impl Default for State {
    fn default() -> Self {
        Self { notify: true, name: TextEdit::new("Ada"), saved: 0 }
    }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = tok::theme(cx.system_dark());
    let title = text("Preferences").key("title").role("heading").level(1).font(type_::TITLE).color(t.text);
    let name = text_input(&s.name, type_::BODY)
        .key("name")
        .label("Display name")
        .single_line()
        .color(t.text)
        .w(240.0)
        .h(36.0)
        .padding(8.0)
        .fill(t.card)
        .on_edit(|s: &mut State| &mut s.name);
    let switch = el()
        .key("notify")
        .role("switch")
        .label("Notifications")
        .checked(s.notify)
        .focusable(true)
        .size(38.0, 22.0)
        .radius(11.0)
        .fill(if s.notify { tok::accent(0, false) } else { t.control_off })
        .on_press(|s: &mut State| s.notify = !s.notify);
    let save = el()
        .key("save")
        .role("button")
        .label("Save")
        .focusable(true)
        .h(36.0)
        .px(16.0)
        .center()
        .fill(t.control_off)
        .child(text("Save").font(type_::LABEL).color(t.text))
        .on_press(|s: &mut State| s.saved += 1);
    let delete = el()
        .key("delete")
        .role("button")
        .label("Delete account")
        .disabled(true)
        .h(36.0)
        .px(16.0)
        .center()
        .child(text("Delete account").font(type_::LABEL).color(t.text_secondary));
    col()
        .w_full()
        .h_full()
        .padding(24.0)
        .gap(16.0)
        .fill(t.bg)
        .child(title)
        .child(name)
        .child(row().gap(12.0).child(text("Notifications").font(type_::BODY).color(t.text)).child(switch))
        .child(row().gap(12.0).child(save).child(delete))
}

fn main() {
    rune::run(AppSpec::new("Accessibility spike", (420.0, 320.0), State::default, view));
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};
    // JSON: the accessibility tree is the toolkit's own JSON dump, walked as a tree in these tests.
    use serde_json::Value;

    fn runtime() -> Runtime<State> {
        let env = Env { system_dark: false, scale: 2.0 };
        let mut rt = Runtime::new(State::default(), view, (420.0, 320.0), env);
        rt.frame(0.0);
        rt
    }

    // Why: The node with author key `key`, searched depth first.
    fn node<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
        if v.get("key").and_then(Value::as_str) == Some(key) {
            return Some(v);
        }
        v.get("children")?.as_array()?.iter().find_map(|c| node(c, key))
    }

    fn get<'a>(tree: &'a Value, key: &str) -> &'a Value {
        node(tree, key).unwrap_or_else(|| panic!("no node {key} in {tree:#}"))
    }

    fn states(n: &Value) -> Vec<&str> {
        n.get("states").and_then(Value::as_array).map_or_else(Vec::new, |a| a.iter().filter_map(Value::as_str).collect())
    }

    fn s<'a>(n: &'a Value, field: &str) -> Option<&'a str> {
        n.get(field).and_then(Value::as_str)
    }

    #[test]
    fn roles_and_names() {
        let tree = runtime().accessibility_json();
        let title = get(&tree, "title");
        assert_eq!(s(title, "role"), Some("heading"), "{title:#}");
        assert_eq!(title.get("level").and_then(Value::as_u64), Some(1));
        assert_eq!(s(get(&tree, "notify"), "role"), Some("switch"));
        assert_eq!(s(get(&tree, "notify"), "name"), Some("Notifications"));
        assert_eq!(s(get(&tree, "save"), "role"), Some("button"));
        assert_eq!(s(get(&tree, "save"), "name"), Some("Save"));
        assert_eq!(s(get(&tree, "name"), "name"), Some("Display name"));
        assert_eq!(s(get(&tree, "name"), "value"), Some("Ada"));
    }

    #[test]
    fn states_follow_the_model() {
        let mut rt = runtime();
        let tree = rt.accessibility_json();
        assert!(states(get(&tree, "notify")).contains(&"checked"));
        assert!(states(get(&tree, "delete")).contains(&"disabled"));

        let (x, y) = rt.find("notify").expect("switch laid out");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(!rt.state.notify);
        let tree = rt.accessibility_json();
        assert!(states(get(&tree, "notify")).contains(&"unchecked"));
    }

    #[test]
    fn focus_is_in_the_tree() {
        let mut rt = runtime();
        let (x, y) = rt.find("name").expect("field laid out");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        let tree = rt.accessibility_json();
        assert!(states(get(&tree, "name")).contains(&"focused"), "{tree:#}");
        assert!(!states(get(&tree, "save")).contains(&"focused"));
    }

    #[test]
    fn a_disabled_button_does_not_press() {
        let mut rt = runtime();
        let (x, y) = rt.find("delete").expect("button laid out");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        let tree = rt.accessibility_json();
        assert!(!get(&tree, "delete").get("actions").and_then(Value::as_array).is_some_and(|a| a.iter().any(|v| v == "click")));
    }
}
