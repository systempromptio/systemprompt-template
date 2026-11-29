use systemprompt_ui_components::feedback::{Banner, Tone};
use systemprompt_ui_components::theme::rune::{Cx, El, col};

use crate::{click, field, focus_order, node, runtime, tokens};

#[derive(Default)]
struct State {
    retried: u32,
    dismissed: bool,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = tokens(cx);
    let mut page =
        col().child(Banner::new("info", Tone::Info, "Sync resumes when you are online.").build(t));
    if !s.dismissed {
        page = page.child(
            Banner::new("failed", Tone::Danger, "The instance refused the token.")
                .title("Sign-in failed")
                .action("Retry", |s: &mut State| s.retried += 1)
                .dismiss("Dismiss", |s: &mut State| s.dismissed = true)
                .build(t),
        );
    }
    page
}

#[test]
fn a_banner_is_a_status_or_an_alert_by_tone() {
    let rt = runtime(State::default(), view);
    let tree = rt.accessibility_json();
    let info = node(&tree, "info");
    assert_eq!(field(info, "role"), Some("status"), "{info:#}");
    assert_eq!(
        field(info, "name"),
        Some("Sync resumes when you are online.")
    );
    let failed = node(&tree, "failed");
    assert_eq!(field(failed, "role"), Some("alert"));
    assert_eq!(field(failed, "name"), Some("Sign-in failed"));
    assert_eq!(
        field(failed, "description"),
        Some("The instance refused the token.")
    );
    assert_eq!(field(node(&tree, "dismiss"), "name"), Some("Dismiss"));
}

#[test]
fn its_action_and_dismiss_are_focusable_in_order_and_act() {
    let mut rt = runtime(State::default(), view);
    assert_eq!(focus_order(&mut rt, 2), ["action", "dismiss"]);
    click(&mut rt, "action");
    assert_eq!(rt.state.retried, 1);
    click(&mut rt, "dismiss");
    assert!(rt.state.dismissed);
}
