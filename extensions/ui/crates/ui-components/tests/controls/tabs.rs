use systemprompt_ui_components::tabs::TabsProps;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::rune::{Cx, El, col, el};

use super::harness::{Harness, children_with_role, has_state, name, role, tokens};

#[derive(Default)]
struct Page {
    tab: usize,
    view: Option<usize>,
}

fn labels(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn view(s: &Page, cx: &mut Cx<Page>) -> El {
    let t = tokens(cx);
    col()
        .gap(t.layout.space.sm)
        .child(
            TabsProps::new(
                "sections",
                "Settings sections",
                labels(&["General", "Network", "Security"]),
            )
            .selected(s.tab)
            .panel("panel")
            .disabled_tab(2)
            .view(t, |s: &mut Page, i| s.tab = i),
        )
        .child(el().key("panel").role("tabpanel").label("Panel"))
        .child(
            SegmentedProps::new("layout", "Layout", labels(&["List", "Grid"]))
                .selected(s.view)
                .view(t, |s: &mut Page, i| s.view = Some(i)),
        )
}

#[test]
fn tabs_are_a_named_tab_list_with_the_selected_tab_marked() {
    for dark in [false, true] {
        let h = Harness::new(Page::default(), view, dark);
        let list = h.node("sections");
        assert_eq!(role(&list), "tab-list", "{list:#}");
        assert_eq!(name(&list), "Settings sections");
        let tabs = children_with_role(&list, "tab");
        assert_eq!(
            tabs.iter().map(|t| name(t)).collect::<Vec<_>>(),
            ["General", "Network", "Security"]
        );
        assert!(has_state(tabs[0], "selected"), "{:#}", tabs[0]);
        assert!(!has_state(tabs[1], "selected"));
        assert!(has_state(tabs[2], "disabled"));
    }
}

#[test]
fn a_click_selects_a_tab_and_a_disabled_one_is_skipped() {
    let mut h = Harness::new(Page::default(), view, false);
    h.click("segment1");
    assert_eq!(h.rt.state.tab, 1);
    h.click("segment2");
    assert_eq!(h.rt.state.tab, 1);
}

#[test]
fn a_segmented_control_is_a_radio_group() {
    let mut h = Harness::new(Page::default(), view, false);
    let group = h.node("layout");
    assert_eq!(role(&group), "radio-group", "{group:#}");
    assert_eq!(name(&group), "Layout");
    assert_eq!(children_with_role(&group, "radio-button").len(), 2);
    h.hover("segment1");
    assert!(h.hovered("segment1"));
}

#[test]
fn tab_enters_the_tab_list_then_the_segmented_control() {
    let mut h = Harness::new(Page::default(), view, false);
    let order = h.focus_order(&["sections", "layout"], 2);
    assert_eq!(
        order,
        ["sections", "layout"],
        "Tab enters each group once; arrows move inside it"
    );
    let mut h = Harness::new(Page::default(), view, false);
    h.tab();
    assert!(
        h.focus_visible("segment0"),
        "focus lands on the selected tab"
    );
}
