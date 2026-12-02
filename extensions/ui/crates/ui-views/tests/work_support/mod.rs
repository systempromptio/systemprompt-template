// Shared by the working pane and the proposal review test binaries: the
// brand matrix, a runtime over any host, element lookups, a pointer press
// and the checks every state takes (labels, focus in reading order).

#![allow(unused_imports, reason = "each test binary uses its own part")]

pub(crate) use systemprompt_ui_tour::probe::{
    assert_focus_in_visual_order, assert_labelled, find, has, matrix, tokens,
};
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Env, Runtime};

pub(crate) const BRAND: Embedded = Embedded::Systemprompt;
pub(crate) const PANE: (f32, f32) = (480.0, 800.0);

pub(crate) fn run<S: 'static>(host: S, view: fn(&S, &mut Cx<S>) -> El, dark: bool) -> Runtime<S> {
    let mut rt = Runtime::new(host, view, PANE, Env::new(dark, 2.0));
    rt.frame(0.0);
    rt
}

pub(crate) fn click<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let e = find(rt, key);
    let (x, y) = (e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

// The focusable elements' keys in focus order, which is tree order.
pub(crate) fn focus_order<S: 'static>(rt: &Runtime<S>) -> Vec<String> {
    rt.elements()
        .into_iter()
        .filter(|e| e.focusable && !e.exiting)
        .filter_map(|e| e.key)
        .collect()
}
