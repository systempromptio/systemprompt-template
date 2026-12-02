#![expect(clippy::panic, reason = "a test helper fails by panicking")]
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{Cx, El, Key, TextEdit, col};

use super::harness::{Harness, children_with_role, has_state, name, role, text, tokens};

struct Form {
    name: TextEdit,
    email: TextEdit,
    error: Option<String>,
}

fn form(error: Option<&str>) -> Form {
    Form {
        name: TextEdit::new("Ada"),
        email: TextEdit::default(),
        error: error.map(str::to_owned),
    }
}

fn view(s: &Form, cx: &mut Cx<Form>) -> El {
    let t = tokens(cx);
    col()
        .gap(t.layout.space.sm)
        .child(
            TextFieldProps::new("name", "Display name")
                .hint("Shown to your team")
                .view(t, &s.name, |s: &mut Form| &mut s.name),
        )
        .child(
            TextFieldProps::new("email", "Email")
                .placeholder("you@example.com")
                .error(s.error.clone())
                .view(t, &s.email, |s: &mut Form| &mut s.email),
        )
        .child(
            TextFieldProps::new("org", "Organisation")
                .disabled(true)
                .view(t, &s.email, |s: &mut Form| &mut s.email),
        )
}

fn input(h: &Harness<Form>, field: &str) -> serde_json::Value {
    let group = h.node(field);
    children_with_role(&group, "text-input")
        .first()
        .map_or_else(|| panic!("no textbox in {group:#}"), |n| (*n).clone())
}

#[test]
fn a_field_is_a_named_group_around_a_named_textbox_with_its_hint() {
    for dark in [false, true] {
        let h = Harness::new(form(None), view, dark);
        let group = h.node("name");
        assert_eq!(role(&group), "group", "{group:#}");
        assert_eq!(name(&group), "Display name");
        let field = input(&h, "name");
        assert_eq!(name(&field), "Display name");
        assert_eq!(text(&field, "value"), Some("Ada"));
        assert_eq!(text(&field, "description"), Some("Shown to your team"));
        assert!(!has_state(&field, "invalid"));
    }
}

#[test]
fn an_error_marks_the_input_invalid_and_describes_it() {
    let h = Harness::new(form(Some("Enter an email address")), view, false);
    let field = input(&h, "email");
    assert!(has_state(&field, "invalid"), "{field:#}");
    assert_eq!(text(&field, "description"), Some("Enter an email address"));
    assert!(!has_state(
        &input(&Harness::new(form(None), view, false), "email"),
        "invalid"
    ));
}

#[test]
fn a_disabled_field_says_so() {
    let h = Harness::new(form(None), view, false);
    assert!(
        has_state(&input(&h, "org"), "disabled"),
        "{:#}",
        input(&h, "org")
    );
}

#[test]
fn typing_goes_through_runes_field_into_the_callers_edit() {
    let mut h = Harness::new(form(None), view, false);
    h.click("email-input");
    assert!(h.focus_within("email"));
    assert!(
        has_state(&input(&h, "email"), "focused"),
        "{:#}",
        input(&h, "email")
    );
    h.press(Key::Text("a".to_owned()));
    h.press(Key::Text("@b".to_owned()));
    assert_eq!(h.rt.state.email.text, "a@b");
    assert_eq!(text(&input(&h, "email"), "value"), Some("a@b"));
}

#[test]
fn tab_follows_the_visual_order_and_skips_the_disabled_field() {
    let mut h = Harness::new(form(None), view, false);
    let order = h.focus_order(&["name", "email", "org"], 3);
    assert_eq!(order[..2], ["name", "email"], "{order:?}");
    assert!(!order.contains(&"org".to_owned()), "{order:?}");
    assert!(h.focus_visible("name") || h.focus_within("name"));
}

fn focus_edge(h: &Harness<Form>, field: &str) -> bool {
    h.rt.elements().iter().any(|e| {
        e.key.as_deref() == Some("focus-edge")
            && e.path.contains(&format!("{field}-shell"))
            && !e.exiting
    })
}

// A click focuses the field the way Fluent's text box shows it: the bottom
// edge turns the focus colour, and no keyboard ring is drawn around it.
#[test]
fn a_click_marks_the_bottom_edge_and_draws_no_ring() {
    let mut h = Harness::new(form(None), view, false);
    assert!(
        !focus_edge(&h, "email"),
        "a resting field has no focus edge"
    );
    h.click("email-input");
    assert!(h.rt.state.email.focused, "the click focused the field");
    assert!(
        focus_edge(&h, "email"),
        "the focused field marks its bottom edge"
    );
    assert!(!focus_edge(&h, "name"), "only the focused field is marked");
    assert!(!h.focus_visible("email"), "a click draws no keyboard ring");
}
