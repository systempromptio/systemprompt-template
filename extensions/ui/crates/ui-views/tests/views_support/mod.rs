// Shared by the sign-in, settings, governance, notifications, Drive and
// Brain test binaries: the size matrix, a runtime over any host, and the
// fixture the library states example draws too. The lookups and the checks
// every state takes are ui-tour's probe.
#![expect(clippy::panic, reason = "a test helper fails by panicking")]
#![allow(unused_imports, reason = "each test binary uses its own part")]

pub(crate) mod fixture;

use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::frame::SizeClass;

pub(crate) use systemprompt_ui_tour::probe::{
    TOUCH, assert_focus_in_visual_order, assert_labelled, assert_still, assert_touch, find, has,
    keys_with, matrix, tokens,
};

pub(crate) const BRAND: Embedded = Embedded::Systemprompt;
pub(crate) const COMPACT: (f32, f32) = (390.0, 844.0);
pub(crate) const REGULAR: (f32, f32) = (1280.0, 800.0);
pub(crate) const WIDE: (f32, f32) = (1600.0, 1000.0);
pub(crate) const HZ: f64 = 120.0;
// Long enough for the slowest motion token any brand declares to land.
pub(crate) const SETTLE: f64 = 2.0;

pub(crate) const fn sizes() -> [(SizeClass, (f32, f32)); 3] {
    [
        (SizeClass::Compact, COMPACT),
        (SizeClass::Regular, REGULAR),
        (SizeClass::Wide, WIDE),
    ]
}

pub(crate) fn run<S: 'static>(
    state: S,
    view: fn(&S, &mut Cx<S>) -> El,
    size: (f32, f32),
    dark: bool,
) -> Runtime<S> {
    let mut rt = Runtime::new(state, view, size, Env::new(dark, 2.0));
    rt.frame(0.0);
    rt
}

pub(crate) fn settle<S: 'static>(rt: &mut Runtime<S>) {
    for _ in 0..(SETTLE * HZ) as usize {
        rt.frame(1.0 / HZ);
    }
}

pub(crate) fn focused<S: 'static>(rt: &Runtime<S>) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|e| e.focused && !e.exiting)
        .and_then(|e| e.key)
}

pub(crate) fn press<S: 'static>(rt: &mut Runtime<S>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    rt.frame(0.0);
}

pub(crate) fn assert_state<S: 'static>(rt: &Runtime<S>, size: SizeClass) {
    assert_labelled(rt);
    assert_focus_in_visual_order(rt);
    if size.is_compact() {
        assert_touch(rt);
    }
}

pub(crate) const fn scheme(dark: bool) -> &'static str {
    if dark { "dark" } else { "light" }
}

pub(crate) fn read<S: 'static, T>(rt: &mut Runtime<S>, f: impl FnOnce(&S) -> T) -> T {
    let mut out = None;
    rt.update(|s, _| out = Some(f(s)));
    let Some(value) = out else {
        panic!("the update did not run");
    };
    value
}
