use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::theme::rune::accesskit::Live;
use systemprompt_ui_components::theme::rune::{Cx, El, col};
use systemprompt_ui_components::theme::rune_kit::root;
use systemprompt_ui_components::toast::{ToastQueue, ToastSpec};

use crate::{click_named, field, node, runtime, scheme_tokens};

#[derive(Default)]
struct State {
    toasts: ToastQueue,
    undone: Vec<u64>,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = scheme_tokens(cx);
    let region = s.toasts.view(
        t,
        "Notifications",
        |s: &mut State| &mut s.toasts,
        |s: &mut State, id| {
            s.undone.push(id);
            s.toasts.dismiss(id);
        },
    );
    root(col(), [region])
}

fn seeded() -> State {
    let mut s = State::default();
    s.toasts.push(
        ToastSpec::new(Tone::Success, "Session archived").undo("Undo"),
        0.0,
    );
    s
}

#[test]
fn the_region_announces_politely_and_shows_the_queued_toast() {
    let rt = runtime(seeded(), view);
    let tree = rt.accessibility_json();
    let toast = node(&tree, "toast-0");
    assert_eq!(field(toast, "role"), Some("status"), "{toast:#}");
    assert_eq!(field(toast, "name"), Some("Session archived"));
    let live = rt
        .accessibility_tree()
        .nodes
        .iter()
        .find(|(_, n)| n.author_id() == Some("toast-region"))
        .and_then(|(_, n)| n.live());
    assert_eq!(live, Some(Live::Polite));
}

#[test]
fn undo_hands_the_id_back_and_the_toast_leaves() {
    let mut rt = runtime(seeded(), view);
    click_named(&mut rt, "Undo");
    assert_eq!(rt.state.undone, vec![0]);
    assert!(rt.state.toasts.is_empty());
}
