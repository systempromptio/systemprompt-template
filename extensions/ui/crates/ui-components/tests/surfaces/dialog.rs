use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::theme::rune::{Cx, El, Key, col, text};
use systemprompt_ui_components::theme::rune_kit::{Button, root};

use crate::{busy, by_role, field, focused, has_state, key, node, runtime, scheme_tokens};

#[derive(Default)]
struct State {
    open: bool,
    saving: bool,
    cancelled: u32,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = scheme_tokens(cx);
    let trigger = Button::new("Delete session")
        .on_press(|s: &mut State| s.open = true)
        .build(&t.kit)
        .key("trigger");
    let mut layer = Vec::new();
    Dialog::new("confirm", "Delete this session?")
        .description("Its transcript is removed from this machine.")
        .open(s.open)
        .close_label("Close")
        .close_disabled(s.saving)
        .on_close(|s: &mut State| s.open = false)
        .child(text("The session has 12 turns.").key("detail"))
        .action(
            DialogAction::new("cancel", "Cancel").on_press(|s: &mut State| {
                s.cancelled += 1;
                s.open = false;
            }),
        )
        .action(
            DialogAction::new("delete", "Delete")
                .kind(ActionKind::Danger)
                .busy(s.saving),
        )
        .build(t, &mut layer);
    root(col().child(trigger), layer)
}

#[test]
fn a_closed_dialog_is_not_in_the_tree() {
    let rt = runtime(State::default(), view);
    assert!(by_role(&rt.accessibility_json(), "dialog").is_none());
}

#[test]
fn it_opens_modal_traps_focus_closes_on_escape_and_returns_focus() {
    let mut rt = runtime(State::default(), view);
    key(&mut rt, Key::Tab);
    assert_eq!(focused(&rt).as_deref(), Some("trigger"));
    key(&mut rt, Key::Text(" ".into()));
    assert!(rt.state.open, "Space presses the focused trigger");

    let tree = rt.accessibility_json();
    let dialog = by_role(&tree, "dialog").expect("the open dialog is in the tree");
    assert_eq!(field(dialog, "name"), Some("Delete this session?"));
    assert_eq!(
        field(dialog, "description"),
        Some("Its transcript is removed from this machine.")
    );
    assert!(has_state(dialog, "modal"), "{dialog:#}");
    assert_eq!(field(node(&tree, "close"), "name"), Some("Close"));

    let inside = ["close", "cancel", "delete"];
    for _ in 0..6 {
        key(&mut rt, Key::Tab);
        let at = focused(&rt).unwrap_or_default();
        assert!(
            inside.contains(&at.as_str()),
            "focus left the dialog for {at:?}"
        );
    }

    key(&mut rt, Key::Escape);
    assert!(!rt.state.open, "Escape closes");
    assert!(by_role(&rt.accessibility_json(), "dialog").is_none());
    assert_eq!(
        focused(&rt).as_deref(),
        Some("trigger"),
        "focus returns to the trigger"
    );
}

#[test]
fn a_footer_action_closes_through_the_callers_state() {
    let mut rt = runtime(
        State {
            open: true,
            ..State::default()
        },
        view,
    );
    crate::click(&mut rt, "cancel");
    assert_eq!(rt.state.cancelled, 1);
    assert!(!rt.state.open);
}

#[test]
fn while_saving_the_action_is_busy_and_escape_does_not_close() {
    let mut rt = runtime(
        State {
            open: true,
            saving: true,
            ..State::default()
        },
        view,
    );
    let tree = rt.accessibility_json();
    assert!(has_state(node(&tree, "delete"), "disabled"));
    assert!(has_state(node(&tree, "close"), "disabled"));
    assert!(busy(&rt, "delete"));
    key(&mut rt, Key::Escape);
    assert!(rt.state.open);
}

#[test]
fn a_destructive_dialog_opens_on_cancel_and_its_confirm_is_filled() {
    let rt = runtime(
        State {
            open: true,
            ..State::default()
        },
        view,
    );
    assert_eq!(focused(&rt).as_deref(), Some("cancel"));
    let t = crate::tokens_static();
    assert_eq!(
        crate::element(&rt, "delete").fill,
        systemprompt_ui_components::button::danger_fill(t)
    );
}
