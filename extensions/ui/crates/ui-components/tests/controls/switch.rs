use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::theme::rune::{Cx, El, col};

use super::harness::{Harness, has_state, name, role, tokens};

#[derive(Default)]
struct Settings {
    sync: bool,
    beta: bool,
}

fn view(s: &Settings, cx: &mut Cx<Settings>) -> El {
    let t = tokens(cx);
    col()
        .gap(t.layout.space.sm)
        .child(
            SwitchProps::new("sync", "Sync sessions", s.sync)
                .view(t, |s: &mut Settings| s.sync = !s.sync),
        )
        .child(
            SwitchProps::new("beta", "Beta features", s.beta)
                .view(t, |s: &mut Settings| s.beta = !s.beta),
        )
        .child(
            SwitchProps::new("managed", "Managed by policy", true)
                .disabled(true)
                .view(t, |_: &mut Settings| {}),
        )
}

#[test]
fn a_switch_is_named_and_off_by_default() {
    for dark in [false, true] {
        let h = Harness::new(Settings::default(), view, dark);
        let sync = h.node("sync");
        assert_eq!(role(&sync), "switch", "{sync:#}");
        assert_eq!(name(&sync), "Sync sessions");
        assert!(has_state(&sync, "unchecked"));
    }
}

// Why: a toggle is a change of state, and state changes land at once
// (native bar, N1), with or without reduced motion.
#[test]
fn a_click_turns_it_on_and_the_thumb_lands_at_once() {
    turns_on_at_once(Harness::new(Settings::default(), view, false));
    turns_on_at_once(Harness::reduced_motion(Settings::default(), view));
}

fn turns_on_at_once(mut h: Harness<Settings>) {
    h.click("sync");
    assert!(h.rt.state.sync);
    assert!(has_state(&h.node("sync"), "checked"));
    h.step();
    assert!(!h.moving("thumb"), "the thumb travelled to its new place");
}

#[test]
fn a_disabled_switch_says_so_and_holds_its_value() {
    let mut h = Harness::new(Settings::default(), view, false);
    let managed = h.node("managed");
    assert!(
        has_state(&managed, "disabled") && has_state(&managed, "checked"),
        "{managed:#}"
    );
    h.click("managed");
    assert!(has_state(&h.node("managed"), "checked"));
}

#[test]
fn hover_and_focus_follow_input_in_visual_order() {
    let mut h = Harness::new(Settings::default(), view, false);
    h.hover_part("beta", "control");
    assert!(h.hovered("beta"));
    assert_eq!(
        h.focus_order(&["sync", "beta", "managed"], 2),
        ["sync", "beta"]
    );
    assert!(h.focus_visible("beta"));
}

fn row_view(s: &Settings, cx: &mut Cx<Settings>) -> El {
    let t = tokens(cx);
    col().w_full().child(
        SwitchProps::new("sync", "Sync sessions", s.sync)
            .description("Keeps your sessions in step")
            .row(t, SizeClass::Regular, |s: &mut Settings| s.sync = !s.sync),
    )
}

fn rect(h: &Harness<Settings>, key: &str) -> [f32; 4] {
    h.rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("no element {key}"))
        .rect
}

#[test]
fn a_settings_row_puts_the_label_over_the_description_and_the_switch_at_the_edge() {
    for dark in [false, true] {
        let h = Harness::new(Settings::default(), row_view, dark);
        let (words, description) = (rect(&h, "sync-words"), rect(&h, "sync-description"));
        let (switch, row) = (rect(&h, "sync"), rect(&h, "sync-row"));
        assert!(
            description[1] > words[1],
            "the description is under the label"
        );
        assert!(
            switch[0] >= words[0] + words[2],
            "the switch is beside the words"
        );
        let (switch_end, row_end) = (switch[0] + switch[2], row[0] + row[2]);
        assert!(
            (switch_end - row_end).abs() < 0.5,
            "the switch sits at the row edge"
        );
        let sync = h.node("sync");
        assert_eq!(role(&sync), "switch");
        assert_eq!(name(&sync), "Sync sessions");
    }
}

#[test]
fn a_settings_row_still_toggles_from_its_switch() {
    let mut h = Harness::new(Settings::default(), row_view, false);
    h.click("sync");
    assert!(h.rt.state.sync);
    assert!(has_state(&h.node("sync"), "checked"));
}
