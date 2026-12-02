use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::theme::rune::{Cx, El, col};
use systemprompt_ui_components::theme::rune_kit::root;
use systemprompt_ui_components::toast::{Toast, ToastRegion};

use crate::{click, click_named, field, node, runtime, scheme_tokens};

#[derive(Default)]
struct State {
    undone: bool,
    closed: bool,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = scheme_tokens(cx);
    let mut region = ToastRegion::new("Notifications");
    if !s.closed {
        region = region.toast(
            Toast::new("saved", Tone::Success, "Saved")
                .description("All changes are on disk.")
                .action("Undo", |s: &mut State, _| s.undone = true)
                .on_close(|s: &mut State| s.closed = true)
                .build(t),
        );
    }
    region = region.toast(Toast::new("lost", Tone::Danger, "Connection lost").build(t));
    root(col(), [region.build(t)])
}

#[test]
fn toasts_sit_in_a_named_region_with_their_tone_roles() {
    let rt = runtime(State::default(), view);
    let tree = rt.accessibility_json();
    let region = node(&tree, "toast-region");
    assert_eq!(field(region, "role"), Some("region"), "{region:#}");
    assert_eq!(field(region, "name"), Some("Notifications"));
    let saved = node(&tree, "saved");
    assert_eq!(field(saved, "role"), Some("status"));
    assert_eq!(field(saved, "name"), Some("Saved"));
    assert_eq!(
        field(saved, "description"),
        Some("All changes are on disk.")
    );
    assert_eq!(field(node(&tree, "lost"), "role"), Some("alert"));
}

#[test]
fn a_toast_action_and_close_act_on_the_callers_state() {
    let mut rt = runtime(State::default(), view);
    click_named(&mut rt, "Undo");
    assert!(rt.state.undone);
    click(&mut rt, "close");
    assert!(rt.state.closed);
}
