//! The empty shell headless at a phone's size: the drawer, Back, the insets,
//! rotation and both appearances, with no destination admitted.

use systemprompt_ui_components::theme::rune::{Env, Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_components::theme::{Embedded, UiTheme, install};

use super::view::insets;
use super::{PhoneSession, PhoneShell, Route, on_key, view};

const PORTRAIT: (f32, f32) = (390.0, 844.0);
const LANDSCAPE: (f32, f32) = (844.0, 390.0);
const HZ: f64 = 60.0;

fn runtime(dark: bool) -> Runtime<PhoneShell> {
    install(UiTheme::embedded(Embedded::Systemprompt));
    let mut rt = Runtime::new(PhoneShell::default(), view, PORTRAIT, Env::new(dark, 3.0));
    rt.on_key = Some(on_key);
    rt.frame(0.0);
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<PhoneShell>) {
    for _ in 0..120 {
        rt.frame(1.0 / HZ);
    }
}

fn tap(rt: &mut Runtime<PhoneShell>, key: &str) {
    let Some((x, y)) = rt.find(key) else {
        panic!("no element keyed {key}");
    };
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn back(rt: &mut Runtime<PhoneShell>) {
    rt.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    settle(rt);
}

fn label_of(rt: &Runtime<PhoneShell>, key: &str) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .and_then(|e| e.label)
}

#[test]
fn the_drawer_control_carries_the_registry_label() {
    let rt = runtime(false);
    let drawer = super::registry::entry(super::registry::DRAWER).map(|e| e.label.to_owned());
    assert!(drawer.is_some());
    assert_eq!(label_of(&rt, "toggle-sidebar"), drawer);
}

#[test]
fn what_the_shell_draws_is_labelled() {
    let mut rt = runtime(true);
    rt.state.set_session(PhoneSession {
        signed_in: true,
        ..PhoneSession::default()
    });
    settle(&mut rt);
    tap(&mut rt, "toggle-sidebar");
    for key in ["close-drawer", "sync", "destinations"] {
        let label = label_of(&rt, key);
        assert!(
            label.is_some_and(|l| !l.is_empty()),
            "{key} has no accessible label"
        );
    }
}

#[test]
fn the_toggle_opens_the_drawer_and_back_closes_it_first() {
    let mut rt = runtime(false);
    rt.state.stack.push(Route::root("runs"));
    tap(&mut rt, "toggle-sidebar");
    assert!(rt.state.drawer.is_open());
    back(&mut rt);
    assert!(!rt.state.drawer.is_open());
    assert_eq!(
        rt.state.stack.depth(),
        1,
        "the drawer took Back, not the stack"
    );
}

#[test]
fn back_pops_the_stack_one_route_at_a_time() {
    let mut rt = runtime(true);
    rt.state.stack.push(Route::root("runs"));
    rt.state
        .stack
        .push(Route::parse("runs/run-1").unwrap_or_else(|| Route::root("runs")));
    back(&mut rt);
    assert_eq!(rt.state.stack.depth(), 1);
    back(&mut rt);
    assert_eq!(rt.state.stack.depth(), 0);
    assert!(rt.find(super::view::HOME_KEY).is_some());
}

#[test]
fn the_keyboard_inset_replaces_the_bottom_one_while_it_is_taller() {
    assert_eq!(insets([24.0, 0.0, 48.0, 0.0], 0.0), [24.0, 0.0, 48.0, 0.0]);
    assert_eq!(
        insets([24.0, 0.0, 48.0, 0.0], 300.0),
        [24.0, 0.0, 300.0, 0.0]
    );
}

#[test]
fn the_bar_sits_below_the_status_bar() {
    let mut rt = runtime(false);
    rt.set_safe_area([24.0, 0.0, 48.0, 0.0]);
    settle(&mut rt);
    let Some(([_, y, _, _], _)) = rt.presented("titlebar") else {
        panic!("the title bar is drawn");
    };
    assert!(y >= 24.0, "the bar starts under the status bar: {y}");
}

#[test]
fn rotation_keeps_the_shell_where_it_was() {
    let mut rt = runtime(false);
    rt.state.stack.push(Route::root("runs"));
    tap(&mut rt, "toggle-sidebar");
    rt.set_viewport(LANDSCAPE, 3.0);
    settle(&mut rt);
    rt.set_viewport(PORTRAIT, 3.0);
    settle(&mut rt);
    assert!(rt.state.drawer.is_open());
    assert_eq!(rt.state.stack.depth(), 1);
}

#[test]
fn signing_out_returns_home_and_drops_a_waiting_route() {
    let mut shell = PhoneShell::default();
    shell.stack.push(Route::root("runs"));
    shell.open(Route::root("approvals"));
    assert!(shell.pending.is_some(), "nothing admits approvals yet");
    shell.set_session(PhoneSession::default());
    assert_eq!(shell.stack.depth(), 0);
    assert!(shell.pending.is_none());
}
