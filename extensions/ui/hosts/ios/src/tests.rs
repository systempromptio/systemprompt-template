//! The host's runtime half driven headless: the spike view on a plain
//! `Runtime` with the same touch, text, focus and accessibility calls the C
//! ABI makes, so they are checked on every target without a GPU.

use systemprompt_ui_components::theme::rune::{Env, Runtime, TouchPhase};
use systemprompt_ui_components::theme::{Embedded, UiTheme, install};

use crate::a11y::{self, Act, Kind, Snapshot};
use crate::focus::{self, Tracker};
use crate::spike::{self, BUTTON_KEY, BUTTON_LABEL, ECHO_KEY, FIELD_LABEL, INPUT_KEY, SIZE, State};
use crate::text;

const KEYBOARD: f32 = 336.0;

fn runtime() -> Runtime<State> {
    install(UiTheme::embedded(Embedded::Systemprompt));
    let mut rt = Runtime::new(State::default(), spike::view, SIZE, Env::new(true, 3.0));
    rt.set_touch_controls(true);
    rt.set_safe_area([62.0, 0.0, 34.0, 0.0]);
    rt.frame(0.0);
    rt
}

fn settle(rt: &mut Runtime<State>) {
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
}

fn tap(rt: &mut Runtime<State>, key: &str) {
    let (x, y) = rt.find(key).expect("element present");
    rt.touch(1, TouchPhase::Started, x, y, 1.0);
    rt.touch(1, TouchPhase::Ended, x, y, 1.05);
    rt.frame(1.0 / 60.0);
}

/// rune-kit keys the editable node inside `TextInput` `input`, under the
/// key the spike gives the control (`note-input`); the tree reports the inner
/// one.
const FIELD_NODE_KEY: &str = "input";

fn focus_field(rt: &mut Runtime<State>) {
    tap(rt, INPUT_KEY);
    let now = focus::read(rt);
    assert!(now.editable, "the field takes text once tapped: {now:?}");
    assert_eq!(now.key.as_deref(), Some(FIELD_NODE_KEY));
    assert!(!now.secure);
}

#[test]
fn the_tree_is_there_at_launch_before_any_input() {
    let rt = runtime();
    let items = a11y::collect(&rt.accessibility_json());
    let field = items.iter().find(|i| i.kind == Kind::TextField);
    let field = field.unwrap_or_else(|| panic!("a text field item: {items:#?}"));
    assert_eq!(field.label, FIELD_LABEL);
    assert_eq!(field.key.as_deref(), Some(FIELD_NODE_KEY));
    assert!(field.frame[2] > 0.0 && field.frame[3] > 0.0, "{field:?}");
    let button = items.iter().find(|i| i.kind == Kind::Button);
    let button = button.unwrap_or_else(|| panic!("a button item: {items:#?}"));
    assert_eq!(button.label, BUTTON_LABEL);
    assert!(button.actions.contains(&"activate"), "{button:?}");
    assert!(items.iter().any(|i| i.kind == Kind::Header), "{items:#?}");
    let echo = spike::echo_line(&State::default());
    assert!(
        items
            .iter()
            .any(|i| i.kind == Kind::Text && i.label == echo),
        "{items:#?}"
    );
}

#[test]
fn typed_and_deleted_text_reaches_the_state() {
    let mut rt = runtime();
    focus_field(&mut rt);
    for ch in ["h", "e", "l", "l", "o"] {
        text::insert(&mut rt, ch, false);
    }
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.note.text, "hello");
    text::delete_backward(&mut rt);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.note.text, "hell");
    text::paste(&mut rt, "o, world");
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.note.text, "hello, world");
    let field = focus::field(&rt).expect("a focused field");
    assert_eq!(field.text.as_deref(), Some("hello, world"));
    assert_eq!(field.selection, [12, 12]);
    assert!(field.caret.is_some());
}

#[test]
fn marked_text_composes_then_commits() {
    let mut rt = runtime();
    focus_field(&mut rt);
    text::insert(&mut rt, "a", false);
    text::set_marked(&mut rt, "にほ", (2, 0));
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.note.text, "a", "a composition is not text yet");
    text::unmark(&mut rt);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.note.text, "aにほ");
    text::set_marked(&mut rt, "か", (1, 0));
    rt.frame(1.0 / 60.0);
    text::insert(&mut rt, "課", false);
    rt.frame(1.0 / 60.0);
    assert_eq!(
        rt.state.note.text, "aにほ課",
        "a commit replaces the composition"
    );
    let field = focus::field(&rt).expect("a focused field");
    assert_eq!(field.selection, [4, 4], "UTF-16 units, not bytes");
}

#[test]
fn the_tracker_follows_focus_and_the_keyboard_keeps_the_controls_clear() {
    let mut rt = runtime();
    let mut tracker = Tracker::default();
    assert!(!tracker.update(&rt), "nothing focused at launch");
    focus_field(&mut rt);
    assert!(tracker.update(&rt));
    assert!(tracker.current().editable);
    assert!(!tracker.update(&rt), "no change, no rebuild");
    rt.set_keyboard_inset(KEYBOARD);
    settle(&mut rt);
    let keyboard_top = SIZE.1 - KEYBOARD;
    for key in [INPUT_KEY, BUTTON_KEY, ECHO_KEY] {
        let ([_, y, _, h], _) = rt.presented(key).expect("element presented");
        assert!(
            y + h <= keyboard_top,
            "{key} ends at {} under {keyboard_top}",
            y + h
        );
    }
}

#[test]
fn voiceover_actions_press_the_button_and_focus_the_field() {
    let mut rt = runtime();
    let mut snapshot = Snapshot::default();
    assert!(snapshot.refresh(&rt));
    assert!(!snapshot.refresh(&rt), "an unchanged tree is not a change");
    let button = snapshot
        .items()
        .iter()
        .find(|i| i.kind == Kind::Button)
        .cloned();
    assert!(a11y::perform(
        &mut rt,
        &button.expect("button"),
        Act::Activate
    ));
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.presses, 1);
    let field = snapshot
        .items()
        .iter()
        .find(|i| i.kind == Kind::TextField)
        .cloned();
    assert!(a11y::perform(&mut rt, &field.expect("field"), Act::Focus));
    rt.frame(1.0 / 60.0);
    assert!(focus::read(&rt).editable);
    assert!(snapshot.refresh(&rt), "the echo line and focus changed");
    let json = snapshot.json();
    assert!(
        json.contains("\"textField\"") && json.contains("\"generation\":2"),
        "{json}"
    );
}
