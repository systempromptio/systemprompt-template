use systemprompt_ui_components::select::{SelectEvents, SelectProps};
use systemprompt_ui_components::theme::rune::{Cx, El, col};
use systemprompt_ui_components::theme::rune_kit::root;

use super::harness::{Harness, children_with_role, has_state, name, role, text, tokens};

struct Pick {
    open: bool,
    model: Option<String>,
    invalid: bool,
    disabled: bool,
}

fn pick(open: bool) -> Pick {
    Pick {
        open,
        model: Some("Fast".to_owned()),
        invalid: false,
        disabled: false,
    }
}

fn view(s: &Pick, cx: &mut Cx<Pick>) -> El {
    let t = tokens(cx);
    let mut layer = Vec::new();
    let options = ["Fast", "Balanced", "Thorough"].map(str::to_owned).to_vec();
    let select = SelectProps::new("model", "Model", options)
        .current(s.model.clone())
        .open(s.open)
        .invalid(s.invalid)
        .disabled(s.disabled)
        .view(
            t,
            &mut layer,
            SelectEvents {
                open: Box::new(|s: &mut Pick, open| s.open = open),
                choose: Box::new(|s: &mut Pick, v: &str| s.model = Some(v.to_owned())),
            },
        );
    root(col().gap(t.layout.space.sm).child(select), layer)
}

const TRIGGER: &str = "model-trigger";

#[test]
fn a_closed_select_is_a_named_collapsed_combobox_showing_its_value() {
    for dark in [false, true] {
        let h = Harness::new(pick(false), view, dark);
        let trigger = h.node(TRIGGER);
        assert_eq!(role(&trigger), "combo-box", "{trigger:#}");
        assert_eq!(name(&trigger), "Model");
        assert_eq!(text(&trigger, "value"), Some("Fast"));
        assert!(has_state(&trigger, "collapsed"));
        assert!(!h.has_node("model-content"));
    }
}

#[test]
fn a_click_opens_the_listbox_with_the_current_option_selected() {
    let mut h = Harness::new(pick(false), view, false);
    h.click(TRIGGER);
    h.settle();
    assert!(h.rt.state.open);
    assert!(has_state(&h.node(TRIGGER), "expanded"));
    let listbox = h.node("model-content");
    assert_eq!(role(&listbox), "list-box", "{listbox:#}");
    let options = children_with_role(&listbox, "list-box-option");
    assert_eq!(
        options.iter().map(|o| name(o)).collect::<Vec<_>>(),
        ["Fast", "Balanced", "Thorough"]
    );
    assert!(has_state(options[0], "selected"), "{:#}", options[0]);
}

#[test]
fn choosing_an_option_sets_the_value_and_closes() {
    let mut h = Harness::new(pick(true), view, false);
    h.click("option2");
    h.settle();
    assert_eq!(h.rt.state.model.as_deref(), Some("Thorough"));
    assert!(!h.rt.state.open);
}

#[test]
fn invalid_and_disabled_are_in_the_tree() {
    let h = Harness::new(
        Pick {
            invalid: true,
            ..pick(false)
        },
        view,
        false,
    );
    assert!(
        has_state(&h.node(TRIGGER), "invalid"),
        "{:#}",
        h.node(TRIGGER)
    );
    let mut h = Harness::new(
        Pick {
            disabled: true,
            ..pick(false)
        },
        view,
        false,
    );
    assert!(has_state(&h.node(TRIGGER), "disabled"));
    h.click(TRIGGER);
    assert!(!h.rt.state.open);
}

#[test]
fn hover_and_focus_reach_the_trigger() {
    let mut h = Harness::new(pick(false), view, false);
    h.hover(TRIGGER);
    assert!(h.hovered(TRIGGER));
    h.tab();
    assert!(h.focus_visible(TRIGGER));
}
