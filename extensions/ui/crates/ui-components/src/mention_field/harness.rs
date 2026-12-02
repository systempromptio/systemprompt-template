//! A headless runtime for the element-tree tests of the mention field, the
//! anchored popover, the multiselect and the sheet dialog: build a view,
//! press keys and points, and read the accessibility tree.

pub(crate) use systemprompt_ui_tour::probe::{
    by_role, has_state as has, keyed_node as find, name, names_of,
};

use crate::theme::rune::{Cx, El, Env, Key, KeyEvent, Runtime};
use crate::theme::{Embedded, Tokens, UiTheme};

pub(crate) const SIZE: (f32, f32) = (720.0, 540.0);
const STEP: f64 = 1.0 / 60.0;

pub(crate) fn tokens<S: 'static>(cx: &Cx<S>) -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(cx.system_dark())
}

pub(crate) fn runtime<S: 'static>(state: S, view: fn(&S, &mut Cx<S>) -> El) -> Runtime<S> {
    let mut rt = Runtime::new(state, view, SIZE, Env::new(false, 2.0));
    rt.frame(0.0);
    settle(&mut rt);
    rt
}

pub(crate) fn settle<S: 'static>(rt: &mut Runtime<S>) {
    for _ in 0..30 {
        rt.frame(STEP);
    }
}

pub(crate) fn key<S: 'static>(rt: &mut Runtime<S>, k: Key) {
    rt.key(KeyEvent::from(k));
    settle(rt);
}

pub(crate) fn type_text<S: 'static>(rt: &mut Runtime<S>, words: &str) {
    for c in words.chars() {
        key(rt, Key::Text(c.to_string()));
    }
}

pub(crate) fn click<S: 'static>(rt: &mut Runtime<S>, target: &str) {
    let (x, y) = rt
        .find(target)
        .unwrap_or_else(|| panic!("{target} is not laid out"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

pub(crate) fn press_at<S: 'static>(rt: &mut Runtime<S>, x: f32, y: f32) {
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

pub(crate) fn focused<S: 'static>(rt: &Runtime<S>) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|e| e.focused)
        .and_then(|e| e.key)
}
