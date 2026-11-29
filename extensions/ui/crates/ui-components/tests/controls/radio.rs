use systemprompt_ui_components::radio::{RadioGroupProps, RadioOption};
use systemprompt_ui_components::theme::rune::{Cx, El, col};

use super::harness::{Harness, children_with_role, has_state, name, role, tokens};

struct Choice {
    model: Option<usize>,
    invalid: bool,
}

fn options() -> Vec<RadioOption> {
    vec![
        RadioOption::new("Fast"),
        RadioOption::new("Balanced").description("The default"),
        RadioOption::new("Thorough").disabled(true),
    ]
}

fn view(s: &Choice, cx: &mut Cx<Choice>) -> El {
    let t = tokens(cx);
    col().gap(t.layout.space.sm).child(
        RadioGroupProps::new("model", "Model", options())
            .selected(s.model)
            .invalid(s.invalid)
            .view(t, |s: &mut Choice, i| s.model = Some(i)),
    )
}

fn start(model: Option<usize>, invalid: bool, dark: bool) -> Harness<Choice> {
    Harness::new(Choice { model, invalid }, view, dark)
}

#[test]
fn a_group_is_named_and_holds_one_radio_per_option() {
    for dark in [false, true] {
        let h = start(Some(1), false, dark);
        let group = h.node("model");
        assert_eq!(role(&group), "radio-group", "{group:#}");
        assert_eq!(name(&group), "Model");
        let radios = children_with_role(&group, "radio-button");
        let names: Vec<&str> = radios.iter().map(|r| name(r)).collect();
        assert_eq!(names, ["Fast", "Balanced", "Thorough"]);
        assert!(
            has_state(radios[1], "checked") || has_state(radios[1], "selected"),
            "{:#}",
            radios[1]
        );
        assert!(has_state(radios[2], "disabled"));
    }
}

#[test]
fn a_click_selects_and_a_disabled_option_does_not() {
    let mut h = start(None, false, false);
    h.click("item0");
    assert_eq!(h.rt.state.model, Some(0));
    h.click("item2");
    assert_eq!(h.rt.state.model, Some(0));
}

#[test]
fn an_invalid_group_says_so() {
    let h = start(None, true, false);
    assert!(
        has_state(&h.node("model"), "invalid"),
        "{:#}",
        h.node("model")
    );
    assert!(!has_state(
        &start(None, false, false).node("model"),
        "invalid"
    ));
}

#[test]
fn tab_enters_the_group_at_the_selected_option() {
    let mut h = start(Some(1), false, false);
    h.tab();
    assert!(h.focus_within("item1"));
    assert!(h.focus_visible("item1"));
    h.hover_part("item0", "control");
    assert!(h.hovered("item0"));
}
