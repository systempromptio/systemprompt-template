use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::shortcut::{Platform, format};
use systemprompt_ui_components::theme::rune::{Cx, El, row};

use super::harness::{Harness, can_click, has_state, name, role, tokens};

#[derive(Default)]
struct Pane {
    pinned: bool,
    menu: bool,
    closed: u32,
}

fn view(s: &Pane, cx: &mut Cx<Pane>) -> El {
    let t = tokens(cx);
    let glyph = &t.kit.glyph;
    row()
        .gap(t.layout.space.sm)
        .child(
            IconButtonProps::new("pin", glyph.check, "Pin sidebar")
                .kind(IconButtonKind::Ghost)
                .pressed(s.pinned)
                .view(t, |s: &mut Pane| s.pinned = !s.pinned),
        )
        .child(
            IconButtonProps::new("more", glyph.chevron_down, "More actions")
                .shortcut("Mod+K")
                .expanded(s.menu)
                .view(t, |s: &mut Pane| s.menu = !s.menu),
        )
        .child(
            IconButtonProps::new("close", glyph.close, "Close")
                .kind(IconButtonKind::Muted)
                .disabled(true)
                .view(t, |s: &mut Pane| s.closed += 1),
        )
}

#[test]
fn an_icon_button_is_named_by_its_label() {
    for dark in [false, true] {
        let h = Harness::new(Pane::default(), view, dark);
        let close = h.node("close");
        assert_eq!(role(&close), "button", "{close:#}");
        assert_eq!(name(&close), "Close");
    }
}

#[test]
fn a_toggle_exposes_pressed_and_flips() {
    let mut h = Harness::new(Pane::default(), view, false);
    assert!(
        has_state(&h.node("pin"), "unchecked"),
        "{:#}",
        h.node("pin")
    );
    h.click("pin");
    assert!(h.rt.state.pinned);
    assert!(has_state(&h.node("pin"), "checked"));
}

#[test]
fn a_menu_trigger_exposes_expanded() {
    let mut h = Harness::new(Pane::default(), view, false);
    assert!(
        has_state(&h.node("more"), "collapsed"),
        "{:#}",
        h.node("more")
    );
    h.click("more");
    assert!(has_state(&h.node("more"), "expanded"));
}

#[test]
fn a_disabled_icon_button_does_not_press() {
    let mut h = Harness::new(Pane::default(), view, false);
    let close = h.node("close");
    assert!(has_state(&close, "disabled"));
    assert!(!can_click(&close));
    h.click("close");
    assert_eq!(h.rt.state.closed, 0);
}

#[test]
fn hover_and_focus_follow_input_in_visual_order() {
    let mut h = Harness::new(Pane::default(), view, false);
    h.hover("more");
    assert!(h.hovered("more"));
    assert_eq!(h.focus_order(&["pin", "more", "close"], 2), ["pin", "more"]);
    assert!(h.focus_visible("more"));
}

#[test]
fn the_name_and_the_shortcut_are_the_tooltip_not_part_of_the_button() {
    let h = Harness::new(Pane::default(), view, false);
    let more =
        h.rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("more"))
            .expect("the more button");
    // Why: the tooltip is the name, then the binding in the platform's
    // notation (native bar N3).
    let binding = format("Mod+K", Platform::current());
    assert_eq!(
        more.help.as_deref(),
        Some(format!("More actions  {binding}").as_str())
    );
    let node = h.node("more");
    let shortcut = node.get("shortcut").and_then(|v| v.as_str());
    assert!(shortcut.is_some_and(|s| !s.is_empty()), "{node:#}");
    assert_eq!(
        name(&node),
        "More actions",
        "the binding is not in the name"
    );
}
