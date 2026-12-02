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
#[expect(
    clippy::large_stack_arrays,
    reason = "a test fixture array, built once"
)]
fn a_click_turns_it_on_and_the_thumb_lands_at_once() {
    for mut h in [
        Harness::new(Settings::default(), view, false),
        Harness::reduced_motion(Settings::default(), view),
    ] {
        h.click("sync");
        assert!(h.rt.state.sync);
        assert!(has_state(&h.node("sync"), "checked"));
        h.step();
        assert!(!h.moving("thumb"), "the thumb travelled to its new place");
    }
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
