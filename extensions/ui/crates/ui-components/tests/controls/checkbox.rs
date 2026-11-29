use systemprompt_ui_components::checkbox::CheckboxProps;
use systemprompt_ui_components::theme::rune::{Cx, El, col};

use super::harness::{Harness, has_state, name, role, text, tokens};

#[derive(Default)]
struct Form {
    terms: bool,
    news: bool,
}

fn view(s: &Form, cx: &mut Cx<Form>) -> El {
    let t = tokens(cx);
    col()
        .gap(t.layout.space.sm)
        .child(
            CheckboxProps::new("terms", "Accept the terms", s.terms)
                .description("Required to continue")
                .view(t, |s: &mut Form| s.terms = !s.terms),
        )
        .child(
            CheckboxProps::new("news", "Send news", s.news)
                .view(t, |s: &mut Form| s.news = !s.news),
        )
        .child(
            CheckboxProps::new("all", "All projects", false)
                .mixed(true)
                .view(t, |_: &mut Form| {}),
        )
        .child(
            CheckboxProps::new("locked", "Locked", true)
                .disabled(true)
                .view(t, |_: &mut Form| {}),
        )
}

#[test]
fn a_checkbox_is_named_described_and_unchecked_by_default() {
    for dark in [false, true] {
        let h = Harness::new(Form::default(), view, dark);
        let terms = h.node("terms");
        assert_eq!(role(&terms), "check-box", "{terms:#}");
        assert_eq!(name(&terms), "Accept the terms");
        assert_eq!(text(&terms, "description"), Some("Required to continue"));
        assert!(has_state(&terms, "unchecked"));
    }
}

#[test]
fn a_click_checks_it() {
    let mut h = Harness::new(Form::default(), view, false);
    h.click("terms");
    assert!(h.rt.state.terms);
    assert!(has_state(&h.node("terms"), "checked"));
}

#[test]
fn mixed_and_disabled_are_in_the_tree() {
    let mut h = Harness::new(Form::default(), view, false);
    assert!(has_state(&h.node("all"), "mixed"), "{:#}", h.node("all"));
    let locked = h.node("locked");
    assert!(
        has_state(&locked, "disabled") && has_state(&locked, "checked"),
        "{locked:#}"
    );
    h.click("locked");
    assert!(has_state(&h.node("locked"), "checked"));
}

#[test]
fn tab_follows_the_visual_order_and_space_toggles() {
    let mut h = Harness::new(Form::default(), view, false);
    assert_eq!(
        h.focus_order(&["terms", "news", "all", "locked"], 3),
        ["terms", "news", "all"]
    );
    h.hover_part("news", "control");
    assert!(h.hovered("news"));
    let mut h = Harness::new(Form::default(), view, false);
    h.tab();
    assert!(h.focus_visible("terms"));
    h.space();
    assert!(h.rt.state.terms);
}
