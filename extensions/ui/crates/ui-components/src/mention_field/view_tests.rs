//! Element-tree tests of the mention field: the picker lists the agent first
//! and then the people, the arrow keys and Return pick, a mention is one token
//! that Backspace takes whole, Escape puts the picker away, and the disabled,
//! invalid and read-only states.

use crate::locale::Locale;
use crate::theme::rune::{Cx, El, Key, TextEdit, col};

use super::harness::{by_role, find, focused, has, key, names_of, runtime, tokens, type_text};
use super::{MentionField, MentionState, Person, choices};

#[derive(Default)]
struct Page {
    field: MentionState,
    disabled: bool,
    read_only: bool,
    error: Option<String>,
    locale: Locale,
}

fn people() -> Vec<Person> {
    ["Ada Lovelace", "Grace Hopper"]
        .iter()
        .enumerate()
        .map(|(i, n)| Person {
            id: format!("p{i}"),
            name: (*n).to_owned(),
        })
        .collect()
}

fn view(s: &Page, cx: &mut Cx<Page>) -> El {
    let t = tokens(cx);
    col().child(
        MentionField::new("note", "Comment")
            .people(people())
            .locale(s.locale)
            .disabled(s.disabled)
            .read_only(s.read_only)
            .error(s.error.clone())
            .view(t, &s.field, |p: &mut Page| &mut p.field),
    )
}

// JSON: the accessibility tree is Rune's own JSON dump.
fn input(tree: &serde_json::Value) -> &serde_json::Value {
    find(tree, "note-input")
        .and_then(|f| by_role(f, "text-input"))
        .expect("the input")
}

fn focus_field(rt: &mut crate::theme::rune::Runtime<Page>) {
    key(rt, Key::Tab);
    assert_eq!(focused(rt).as_deref(), Some("input"));
}

#[test]
fn choices_put_the_agent_first_and_keep_only_names_holding_the_word() {
    let all: Vec<String> = choices("", Some("Agent"), &people())
        .into_iter()
        .map(|c| c.label)
        .collect();
    assert_eq!(all, ["Agent", "Ada Lovelace", "Grace Hopper"]);
    let some: Vec<String> = choices("gr", Some("Agent"), &people())
        .into_iter()
        .map(|c| c.label)
        .collect();
    assert_eq!(some, ["Grace Hopper"]);
    assert!(choices("a", Some("Agent"), &people())[0].agent);
}

#[test]
fn an_at_opens_the_picker_with_the_agent_first_then_people() {
    let mut rt = runtime(Page::default(), view);
    assert!(by_role(&rt.accessibility_json(), "list-box").is_none());
    focus_field(&mut rt);
    type_text(&mut rt, "@");
    let tree = rt.accessibility_json();
    let list = by_role(&tree, "list-box").unwrap_or_else(|| panic!("{tree:#}"));
    assert_eq!(
        names_of(list, "list-box-option"),
        ["Agent", "Ada Lovelace", "Grace Hopper"]
    );
    type_text(&mut rt, "gr");
    let tree = rt.accessibility_json();
    assert_eq!(names_of(&tree, "list-box-option"), ["Grace Hopper"]);
}

#[test]
fn arrows_and_return_pick_a_mention_that_draws_as_one_token() {
    let mut rt = runtime(Page::default(), view);
    focus_field(&mut rt);
    type_text(&mut rt, "hi @");
    key(&mut rt, Key::Down);
    key(&mut rt, Key::Down);
    key(&mut rt, Key::Up);
    key(&mut rt, Key::Enter);
    let edit = &rt.state.field.edit;
    assert_eq!(edit.text, "hi @Ada Lovelace ");
    let pills: Vec<String> = edit.pills().map(|(_, id)| id.to_owned()).collect();
    assert_eq!(pills, ["p0"]);
    assert!(by_role(&rt.accessibility_json(), "list-box").is_none());
}

#[test]
fn backspace_takes_a_mention_whole() {
    let mut rt = runtime(Page::default(), view);
    focus_field(&mut rt);
    type_text(&mut rt, "@");
    key(&mut rt, Key::Enter);
    assert_eq!(rt.state.field.edit.text, "@Agent ");
    key(&mut rt, Key::Backspace);
    key(&mut rt, Key::Backspace);
    assert_eq!(rt.state.field.edit.text, "");
}

#[test]
fn a_mention_written_as_text_is_taken_whole_too() {
    let mut field = MentionState {
        edit: TextEdit::new("hi @Ada Lovelace"),
        ..MentionState::default()
    };
    field.edit.set_caret(field.edit.text.len());
    let mut rt = runtime(
        Page {
            field,
            ..Page::default()
        },
        view,
    );
    focus_field(&mut rt);
    key(&mut rt, Key::End);
    key(&mut rt, Key::Backspace);
    assert_eq!(rt.state.field.edit.text, "hi ");
}

#[test]
fn escape_puts_the_picker_away_and_keeps_the_text() {
    let mut rt = runtime(Page::default(), view);
    focus_field(&mut rt);
    type_text(&mut rt, "@a");
    assert!(by_role(&rt.accessibility_json(), "list-box").is_some());
    key(&mut rt, Key::Escape);
    assert!(by_role(&rt.accessibility_json(), "list-box").is_none());
    assert_eq!(rt.state.field.edit.text, "@a");
    type_text(&mut rt, " @");
    assert!(
        by_role(&rt.accessibility_json(), "list-box").is_some(),
        "a new @ opens it again"
    );
}

#[test]
fn a_disabled_field_opens_no_picker_and_an_invalid_one_says_why() {
    let field = MentionState {
        edit: TextEdit::new("@"),
        ..MentionState::default()
    };
    let rt = runtime(
        Page {
            field,
            disabled: true,
            ..Page::default()
        },
        view,
    );
    let tree = rt.accessibility_json();
    assert!(by_role(&tree, "list-box").is_none());
    assert!(has(input(&tree), "disabled"), "{tree:#}");
    let rt = runtime(
        Page {
            error: Some("Write a comment first".into()),
            ..Page::default()
        },
        view,
    );
    let tree = rt.accessibility_json();
    assert!(has(input(&tree), "invalid"), "{tree:#}");
}

#[test]
fn a_reader_who_may_only_view_sees_the_note_in_the_fields_place() {
    let rt = runtime(
        Page {
            read_only: true,
            locale: Locale::Fr,
            ..Page::default()
        },
        view,
    );
    let tree = rt.accessibility_json();
    assert!(find(&tree, "note-input").is_none());
    let note = find(&tree, "note-note").expect("the note");
    assert!(note.to_string().contains("pas les écrire"), "{note:#}");
}

#[test]
fn the_agent_row_speaks_the_locale() {
    let mut rt = runtime(
        Page {
            locale: Locale::Es,
            ..Page::default()
        },
        view,
    );
    focus_field(&mut rt);
    type_text(&mut rt, "@");
    let tree = rt.accessibility_json();
    assert_eq!(names_of(&tree, "list-box-option")[0], "Agente");
    assert_eq!(
        by_role(&tree, "list-box").map(super::harness::name),
        Some("Mencionar a alguien")
    );
}
