//! The row editor drawn: `DynWork`'s servers and variables editors (rows
//! added up to a maximum and removed, a repeated name marked on each row
//! that holds it, a variable's name in capitals as it is typed), and every
//! state: empty, full, disabled, busy and Compact.

use super::harness::{
    busy as is_busy, click, element, field, find, has, key, node, runtime, tokens,
};
use super::{EditorRow, EditorRowKind, RowEditor, RowEvents, repeated_flags};
use crate::locale::Locale;
use crate::size_class::SizeClass;
use crate::theme::rune::{Cx, El, Key, TextEdit};

struct State {
    names: Vec<TextEdit>,
    values: Vec<TextEdit>,
    kind: EditorRowKind,
    max: usize,
    disabled: bool,
    busy: bool,
    class: SizeClass,
    locale: Locale,
}

impl State {
    fn with(kind: EditorRowKind, names: &[&str]) -> Self {
        Self {
            names: names.iter().map(|n| TextEdit::new(*n)).collect(),
            values: names.iter().map(|_| TextEdit::new("")).collect(),
            kind,
            max: 3,
            disabled: false,
            busy: false,
            class: SizeClass::Regular,
            locale: Locale::En,
        }
    }
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let t = tokens();
    let names: Vec<&str> = s.names.iter().map(|e| e.text.as_str()).collect();
    let rows = repeated_flags(&names)
        .into_iter()
        .zip(s.names.iter().zip(&s.values))
        .map(|(repeated, (name, value))| EditorRow {
            name,
            value: (s.kind != EditorRowKind::List).then_some(value),
            repeated,
        })
        .collect();
    let events = RowEvents {
        name: |s: &mut State, i| &mut s.names[i],
        value: Some(|s: &mut State, i| &mut s.values[i]),
        add: |s: &mut State| {
            s.names.push(TextEdit::new(""));
            s.values.push(TextEdit::new(""));
        },
        remove: |s: &mut State, i| {
            s.names.remove(i);
            s.values.remove(i);
        },
    };
    RowEditor::new("ed", "Variables", s.kind, events)
        .rows(rows)
        .locale(s.locale)
        .max(s.max)
        .disabled(s.disabled)
        .busy(s.busy)
        .size_class(s.class)
        .build(t)
}

#[test]
fn an_empty_editor_says_so_and_can_add() {
    let mut rt = runtime(State::with(EditorRowKind::Variables, &[]), view);
    let tree = rt.accessibility_json();
    assert!(find(&tree, "ed-empty").is_some(), "{tree:#}");
    assert!(!has(node(&tree, "ed-add"), "disabled"));
    click(&mut rt, "ed-add");
    assert_eq!(rt.state.names.len(), 1);
    assert!(find(&rt.accessibility_json(), "ed-empty").is_none());
}

#[test]
fn the_empty_line_is_the_kits_muted_empty_line() {
    let rt = runtime(State::with(EditorRowKind::Variables, &[]), view);
    let t = tokens();
    let line = element(&rt, "ed-empty").unwrap_or_else(|| panic!("no empty line"));
    let editor = element(&rt, "ed").unwrap_or_else(|| panic!("no editor"));
    assert_eq!(line.text_color, Some(t.kit.c.text_muted));
    assert_eq!(line.role, "text");
    assert!(
        (line.rect[2] - editor.rect[2]).abs() < 0.5,
        "the line spans the editor"
    );
}

#[test]
fn adding_stops_at_the_maximum_and_says_why() {
    let mut rt = runtime(State::with(EditorRowKind::Servers, &["a", "b"]), view);
    click(&mut rt, "ed-add");
    assert_eq!(rt.state.names.len(), 3);
    let tree = rt.accessibility_json();
    assert!(has(node(&tree, "ed-add"), "disabled"), "{tree:#}");
    assert!(find(&tree, "ed-full").is_some());
    click(&mut rt, "ed-add");
    assert_eq!(rt.state.names.len(), 3);
}

#[test]
fn remove_takes_its_own_row() {
    let mut rt = runtime(State::with(EditorRowKind::Servers, &["a", "b", "c"]), view);
    click(&mut rt, "ed-row-1-remove");
    let left: Vec<&str> = rt.state.names.iter().map(|e| e.text.as_str()).collect();
    assert_eq!(left, ["a", "c"]);
}

#[test]
fn each_row_holding_a_repeated_name_is_marked() {
    let rt = runtime(
        State::with(EditorRowKind::Variables, &["A", "B", "A"]),
        view,
    );
    let tree = rt.accessibility_json();
    let marked = |i: usize| {
        let input = node(&tree, &format!("ed-row-{i}-name-input"));
        has(node(input, "input"), "invalid")
    };
    assert!(marked(0), "{tree:#}");
    assert!(!marked(1));
    assert!(marked(2));
}

#[test]
fn a_variable_name_is_written_in_capitals_as_it_is_typed() {
    let mut rt = runtime(State::with(EditorRowKind::Variables, &[""]), view);
    click(&mut rt, "ed-row-0-name-input");
    key(&mut rt, Key::Text("api_key".into()));
    assert_eq!(rt.state.names[0].text, "API_KEY");
}

#[test]
fn a_server_name_keeps_its_case() {
    let mut rt = runtime(State::with(EditorRowKind::Servers, &[""]), view);
    click(&mut rt, "ed-row-0-name-input");
    key(&mut rt, Key::Text("docs".into()));
    assert_eq!(rt.state.names[0].text, "docs");
}

#[test]
fn disabled_and_busy_editors_change_nothing() {
    for (disabled, busy) in [(true, false), (false, true)] {
        let mut state = State::with(EditorRowKind::Servers, &["a"]);
        state.disabled = disabled;
        state.busy = busy;
        let mut rt = runtime(state, view);
        let tree = rt.accessibility_json();
        assert!(has(node(&tree, "ed-add"), "disabled"));
        assert!(has(node(&tree, "ed-row-0-remove"), "disabled"));
        assert_eq!(is_busy(&rt, "ed"), busy);
        click(&mut rt, "ed-row-0-remove");
        assert_eq!(rt.state.names.len(), 1);
    }
}

#[test]
fn a_compact_row_stacks_its_fields() {
    let mut state = State::with(EditorRowKind::Servers, &["a"]);
    state.class = SizeClass::Compact;
    let rt = runtime(state, view);
    let name = element(&rt, "ed-row-0-name")
        .map(|e| e.rect)
        .unwrap_or_default();
    let value = element(&rt, "ed-row-0-value")
        .map(|e| e.rect)
        .unwrap_or_default();
    assert!(value[1] > name[1], "{name:?} {value:?}");
    let mut wide = State::with(EditorRowKind::Servers, &["a"]);
    wide.class = SizeClass::Wide;
    let rt = runtime(wide, view);
    let name = element(&rt, "ed-row-0-name")
        .map(|e| e.rect)
        .unwrap_or_default();
    let value = element(&rt, "ed-row-0-value")
        .map(|e| e.rect)
        .unwrap_or_default();
    assert!(value[0] > name[0], "{name:?} {value:?}");
}

#[test]
fn the_words_follow_the_locale() {
    let mut state = State::with(EditorRowKind::List, &["x"]);
    state.locale = Locale::Es;
    let rt = runtime(state, view);
    let tree = rt.accessibility_json();
    assert_eq!(field(node(&tree, "ed-add"), "name"), Some("Añadir"));
    assert_eq!(
        field(node(&tree, "ed-row-0-remove"), "name"),
        Some("Quitar la fila 1")
    );
}
