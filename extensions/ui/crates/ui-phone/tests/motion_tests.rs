// The phone's motion profile: a push slides over the page it covers and a
// pop reverses it, a back drag follows the finger and settles from position
// and velocity, the drawer dims the page with the falloff and snaps, a
// docked bottom rides the keyboard, and reduced motion lands all of it at
// once. Press feedback is a tone that lands in one frame.

use systemprompt_identifiers::CallId;
use systemprompt_ui_phone::components::motion;
use systemprompt_ui_phone::components::theme::current;
use systemprompt_ui_phone::components::theme::rune::{Cx, El, Env, Runtime, TouchPhase, col, el};
use systemprompt_ui_phone::view::{
    BACK_KEY, CONNECTION_DOT_KEY, Ctx, HEADER_RULE_KEY, Insets, KEYBOARD_LIFT_KEY, TOGGLE_KEY,
    keyboard_lift, layer_key,
};
use systemprompt_ui_phone::{HapticKind, PhoneState, Screen};

use crate::support::{COMPACT, approval, find, has, run, settle, signed_in, tap, with_approvals};

const STEP: f64 = 1.0 / 60.0;
const Y: f32 = 400.0;
const NEAR: f32 = 1.0;

fn tokens() -> &'static systemprompt_ui_phone::components::theme::Tokens {
    current().tokens(false)
}

fn on_a_card(reduced: bool) -> Runtime<PhoneState> {
    let (mut state, _) = signed_in(COMPACT);
    state.reduced_motion = reduced;
    state.routes.reset(Screen::Approvals);
    with_approvals(&mut state, vec![approval("a1", 5)]);
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "approval-a1");
    settle(&mut rt);
    rt
}

fn x_of(rt: &Runtime<PhoneState>, screen: &Screen) -> f32 {
    find(rt, &layer_key(screen)).rect[0]
}

fn card() -> Screen {
    Screen::Approval(CallId::new("a1"))
}

// Drags from the leading edge to each x in turn, one frame of `dt` apiece,
// and holds there without letting go.
fn drag(rt: &mut Runtime<PhoneState>, xs: &[f32], dt: f64) -> f64 {
    let mut clock = 0.0;
    rt.touch(1, TouchPhase::Started, 2.0, Y, clock);
    rt.frame(dt);
    for &x in xs {
        clock += dt;
        rt.touch(1, TouchPhase::Moved, x, Y, clock);
        rt.frame(dt);
    }
    clock
}

fn release(rt: &mut Runtime<PhoneState>, x: f32, clock: f64) {
    rt.touch(1, TouchPhase::Ended, x, Y, clock);
    settle(rt);
}

#[test]
fn a_push_then_a_pop_land_at_once_under_reduced_motion() {
    let (mut state, _) = signed_in(COMPACT);
    state.reduced_motion = true;
    state.routes.reset(Screen::Approvals);
    with_approvals(&mut state, vec![approval("a1", 5)]);
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "approval-a1");
    assert!(
        x_of(&rt, &card()).abs() < NEAR,
        "the card is in place at once"
    );
    let drift = -tokens().motion.drift * COMPACT.0;
    let under = x_of(&rt, &Screen::Approvals);
    assert!(
        (under - drift).abs() < NEAR,
        "the list drifted at once: {under}"
    );
    tap(&mut rt, BACK_KEY);
    assert_eq!(rt.state.routes.top(), &Screen::Approvals);
    assert!(
        x_of(&rt, &Screen::Approvals).abs() < NEAR,
        "the list is back at once"
    );
    let leaving = layer_key(&card());
    assert!(
        !rt.elements()
            .iter()
            .any(|e| e.key.as_deref() == Some(leaving.as_str())),
        "the card left at once"
    );
}

#[test]
fn a_push_slides_the_page_in_from_the_trailing_edge_and_a_pop_reverses_it() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Approvals);
    with_approvals(&mut state, vec![approval("a1", 5)]);
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "approval-a1");
    rt.frame(STEP);
    let entering = x_of(&rt, &card());
    assert!(
        entering > NEAR && entering < COMPACT.0,
        "mid-push the card is on its way: {entering}"
    );
    settle(&mut rt);
    assert!(x_of(&rt, &card()).abs() < NEAR);
    tap(&mut rt, BACK_KEY);
    rt.frame(STEP);
    let uncovering = x_of(&rt, &Screen::Approvals);
    assert!(
        uncovering < -NEAR,
        "mid-pop the list is still drifting back: {uncovering}"
    );
    settle(&mut rt);
    assert!(x_of(&rt, &Screen::Approvals).abs() < NEAR);
}

#[test]
fn mid_drag_progress_maps_to_the_offset_and_the_dim() {
    let mut rt = on_a_card(false);
    let pulled = 0.3;
    let x = COMPACT.0.mul_add(pulled, 2.0);
    drag(&mut rt, &[x * 0.5, x], STEP);
    let t = tokens();
    let top = x_of(&rt, &card());
    assert!(
        COMPACT.0.mul_add(-pulled, top).abs() < 2.0,
        "the card follows the finger: {top}"
    );
    let under = x_of(&rt, &Screen::Approvals);
    let drift = motion::drift_offset(t, 1.0 - pulled, COMPACT.0);
    assert!(
        (under - drift).abs() < 2.0,
        "the list drifts with it: {under} vs {drift}"
    );
    let dim = find(&rt, "nav-dim").opacity;
    let want = motion::dim_level(t, 1.0 - pulled);
    assert!(
        (dim - want).abs() < 0.02,
        "the dim follows the falloff: {dim} vs {want}"
    );
}

#[test]
fn a_fast_flick_past_thirty_percent_completes() {
    let mut rt = on_a_card(false);
    let end = COMPACT.0 * 0.32;
    let clock = drag(&mut rt, &[end / 3.0, end * 2.0 / 3.0, end], STEP);
    release(&mut rt, end, clock);
    assert_eq!(
        rt.state.routes.top(),
        &Screen::Approvals,
        "the flick went back"
    );
}

#[test]
fn a_slow_drag_under_halfway_cancels() {
    let mut rt = on_a_card(false);
    let end = COMPACT.0 * 0.45;
    let xs: Vec<f32> = (1..=90).map(|i| end * i as f32 / 90.0).collect();
    let clock = drag(&mut rt, &xs, 0.05);
    release(&mut rt, end, clock);
    assert_eq!(rt.state.routes.top(), &card(), "the card stays");
    assert!(x_of(&rt, &card()).abs() < NEAR, "and settles back in place");
    assert!(!rt.state.routes.is_dragging_back());
}

#[test]
fn the_drawer_dims_the_page_with_the_falloff_and_snaps_when_a_drag_opens_it() {
    let (state, platform) = signed_in(COMPACT);
    let mut rt = run(state, COMPACT, false);
    let width = COMPACT.0 * 0.85;
    let x = width.mul_add(0.4, 2.0);
    let clock = drag(&mut rt, &[x * 0.5, x], STEP);
    let f = rt.state.drawer.fraction();
    let dim = find(&rt, "nav-scrim").opacity;
    let want = motion::dim_level(tokens(), f);
    assert!(
        (dim - want).abs() < 0.02,
        "scrim {dim} vs falloff {want} at {f}"
    );
    let shift = find(&rt, "main-shift").rect[0];
    let drift = -motion::drift_offset(tokens(), f, width);
    assert!(
        (shift - drift).abs() < 2.0,
        "the page drifts under it: {shift} vs {drift}"
    );
    release(&mut rt, x, clock);
    assert!(rt.state.drawer.is_open(), "a quick drag opens it");
    assert_eq!(platform.haptics(), vec![HapticKind::Snap]);
}

#[test]
fn rows_and_buttons_take_the_press_tone_in_one_frame() {
    let (mut state, _) = signed_in(COMPACT);
    state.drawer.open();
    let mut rt = run(state, COMPACT, false);
    settle(&mut rt);
    let key = "nav-approvals";
    let (x, y) = rt.find(key).expect("laid out");
    rt.touch(2, TouchPhase::Started, x, y, 0.0);
    rt.frame(STEP);
    let press = find(&rt, key).press;
    assert!(press > 0.99, "{key} is pressed within a frame: {press}");
    rt.touch(2, TouchPhase::Cancelled, x, y, STEP);
    rt.frame(STEP);
    let mut rt = on_a_card(false);
    let (x, y) = rt.find("allow").expect("laid out");
    rt.touch(3, TouchPhase::Started, x, y, 0.0);
    rt.frame(STEP);
    let press = find(&rt, "allow").press;
    assert!(
        press > 0.99,
        "the button is pressed within a frame: {press}"
    );
    rt.touch(3, TouchPhase::Cancelled, x, y, STEP);
}

#[test]
fn the_header_is_one_flat_row_with_a_ghost_toggle_a_dot_and_no_rule_at_the_top() {
    let (state, _) = signed_in(COMPACT);
    let rt = run(state, COMPACT, true);
    assert!(find(&rt, TOGGLE_KEY).fill.a < 0.01, "the toggle has no box");
    assert!(has(&rt, CONNECTION_DOT_KEY));
    assert!(
        find(&rt, HEADER_RULE_KEY).opacity < 0.01,
        "no rule over unscrolled content"
    );
}

fn dock_view(s: &PhoneState, cx: &mut Cx<PhoneState>) -> El {
    let t = current().tokens(false);
    let reduced = cx.is_reduced_motion();
    let overlay = systemprompt_ui_phone::view::Overlay::new();
    let c = Ctx {
        t,
        size: systemprompt_ui_phone::components::size_class::SizeClass::from_width(s.viewport.0),
        now: s.now,
        locale: s.locale,
        reduced,
        insets: Insets {
            keyboard: cx.keyboard_inset(),
            ..Insets::default()
        },
        keyboard: motion::keyboard_spring(t, s.keyboard_motion, reduced || s.reduced_motion),
        overlay: &overlay,
    };
    let dock = el().key("dock").w_full().h(t.density.compact.hit);
    col()
        .w_full()
        .h_full()
        .child(col().key("above").w_full().grow(1.0))
        .child(keyboard_lift(dock, &c))
}

// Where the dock's top is a tenth of a second after the keyboard rises.
fn dock_after_rise(motion: Option<(f32, u32)>, reduced: bool) -> (f32, f32, f32) {
    let (mut state, _) = signed_in(COMPACT);
    state.keyboard_motion = motion;
    state.reduced_motion = reduced;
    let mut rt = Runtime::new(state, dock_view, COMPACT, Env::new(false, 2.0));
    rt.frame(0.0);
    settle(&mut rt);
    let rest = find(&rt, "dock").rect[1];
    rt.set_keyboard_inset(300.0);
    for _ in 0..6 {
        rt.frame(STEP);
    }
    assert!(has(&rt, KEYBOARD_LIFT_KEY));
    let early = find(&rt, "dock").rect[1];
    settle(&mut rt);
    (rest, early, find(&rt, "dock").rect[1])
}

#[test]
fn set_keyboard_motion_sets_how_the_dock_follows_the_keyboard() {
    let (mut state, _) = signed_in(COMPACT);
    state.set_keyboard_motion(0.4, 7);
    assert_eq!(state.keyboard_motion, Some((0.4, 7)));
    let (rest, slow, end) = dock_after_rise(Some((0.6, 7)), false);
    assert!(
        (rest - end - 300.0).abs() < NEAR,
        "the dock ends above the keyboard"
    );
    assert!(
        slow < rest - NEAR && slow > end + NEAR,
        "a slow keyboard: on its way at {slow}"
    );
    let (_, fast, _) = dock_after_rise(Some((0.05, 7)), false);
    assert!(
        (fast - end).abs() < NEAR,
        "a quick keyboard has landed: {fast}"
    );
    let (_, reduced, _) = dock_after_rise(Some((0.6, 7)), true);
    assert!(
        (reduced - end).abs() < NEAR,
        "reduced motion lands at once: {reduced}"
    );
}
