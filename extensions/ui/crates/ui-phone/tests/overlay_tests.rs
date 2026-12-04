// The overlay layer: a bottom sheet (its place, its rows, the ways it is
// dismissed, the keyboard), a confirmation, the toasts and their timeout,
// and where the layer stands between the stack and the drawer.

use systemprompt_ui_phone::components::feedback::Tone;
use systemprompt_ui_phone::components::motion;
use systemprompt_ui_phone::components::size_class::SizeClass;
use systemprompt_ui_phone::components::theme::current;
use systemprompt_ui_phone::components::theme::rune::{Cx, El, Env, Runtime, TouchPhase, col, el};
use systemprompt_ui_phone::components::toast::ToastSpec;
use systemprompt_ui_phone::view::overlay::{
    Confirm, SHEET_GRABBER_SUFFIX, SHEET_SUFFIX, Sheet, TOASTS_KEY,
};
use systemprompt_ui_phone::view::{Ctx, DRAWER_KEY, Insets, Overlay};
use systemprompt_ui_phone::{PhoneState, Screen};

use crate::support::{COMPACT, TOUCH, find, has, run, settle, signed_in, tap};

const NEAR: f32 = 1.0;
const HOME_INDICATOR: f32 = 34.0;

// A page that opens a sheet while `confirm_cancel` is set and a confirmation
// while `listening` is: two flags the phone already has, standing in
// for a screen's own "is it open".
fn page(s: &PhoneState, cx: &mut Cx<PhoneState>) -> El {
    let t = current().tokens(false);
    let reduced = cx.is_reduced_motion() || s.reduced_motion;
    let overlay = Overlay::new();
    let c = Ctx {
        t,
        size: SizeClass::from_width(s.viewport.0),
        now: s.now,
        locale: s.locale,
        reduced,
        insets: Insets {
            bottom: HOME_INDICATOR,
            keyboard: cx.keyboard_inset(),
            ..Insets::default()
        },
        keyboard: motion::keyboard_spring(t, s.keyboard_motion, reduced),
        overlay: &overlay,
    };
    if s.confirm_cancel {
        let mut layer = c.overlay.layer();
        layer.push(el().key("opened-first"));
        // The steer draft stands in for a title a person wrote.
        let title = if s.steer.text.is_empty() {
            "Choose an agent".to_owned()
        } else {
            s.steer.text.clone()
        };
        let sheet = Sheet::new("pick", title, |s: &mut PhoneState| {
            s.confirm_cancel = false;
        })
        .action(&c, "pick-builder", "builder", |s: &mut PhoneState| {
            s.confirm_cancel = false;
            s.notice = Some("builder".to_owned());
        })
        .action(&c, "pick-reviewer", "reviewer", |s: &mut PhoneState| {
            s.confirm_cancel = false;
        });
        c.overlay.sheet(&c, s, sheet);
    }
    if s.listening {
        c.overlay.confirm(
            &c,
            Confirm {
                key: "ask",
                title: "Delete this schedule?".to_owned(),
                body: "It stops running.".to_owned(),
                cancel: "Cancel".to_owned(),
                confirm: "Delete".to_owned(),
                destructive: true,
            },
            |s: &mut PhoneState| s.listening = false,
            |s: &mut PhoneState| {
                s.listening = false;
                s.notice = Some("deleted".to_owned());
            },
        );
    }
    col()
        .key("root")
        .w_full()
        .h_full()
        .child(col().key("under").w_full().grow(1.0))
        .children(c.overlay.drain(&c, s))
}

fn mount(set: impl FnOnce(&mut PhoneState)) -> Runtime<PhoneState> {
    let (mut state, _) = signed_in(COMPACT);
    state.reduced_motion = true;
    set(&mut state);
    let mut rt = Runtime::new(state, page, COMPACT, Env::new(false, 2.0));
    rt.poll = Some(|state, _, tx| state.poll(tx));
    rt.frame(0.0);
    settle(&mut rt);
    rt
}

fn sheet_key() -> String {
    format!("pick{SHEET_SUFFIX}")
}

fn drag_grabber(rt: &mut Runtime<PhoneState>, by: f32) {
    let (x, y) = rt
        .find(&format!("pick{SHEET_GRABBER_SUFFIX}"))
        .expect("the grabber");
    rt.touch(1, TouchPhase::Started, x, y, 0.0);
    for step in 1..=10u8 {
        let at = (by / 10.0).mul_add(f32::from(step), y);
        rt.touch(1, TouchPhase::Moved, x, at, 0.05 * f64::from(step));
        rt.frame(0.05);
    }
    rt.touch(1, TouchPhase::Ended, x, y + by, 1.0);
    settle(rt);
}

#[test]
fn a_sheet_sits_at_the_foot_clear_of_the_home_indicator_with_touch_rows() {
    let rt = mount(|s| s.confirm_cancel = true);
    let sheet = find(&rt, &sheet_key());
    assert_eq!(sheet.role, "dialog");
    assert_eq!(sheet.label.as_deref(), Some("Choose an agent"));
    let foot = sheet.rect[1] + sheet.rect[3];
    assert!((foot - COMPACT.1).abs() < NEAR, "the sheet ends at {foot}");
    assert!(
        (sheet.rect[2] - COMPACT.0).abs() < NEAR,
        "and runs edge to edge"
    );
    let last = find(&rt, "pick-reviewer");
    assert!(last.rect[3] >= TOUCH - NEAR, "a row is a touch target");
    assert!(
        last.rect[1] + last.rect[3] <= COMPACT.1 - HOME_INDICATOR + NEAR,
        "the last row is clear of the home indicator"
    );
    let order: Vec<String> = rt.elements().into_iter().filter_map(|e| e.key).collect();
    let at = |key: &str| {
        order
            .iter()
            .position(|k| k == key)
            .unwrap_or_else(|| panic!("no {key} in the tree"))
    };
    assert!(
        at("opened-first") < at(&sheet_key()),
        "what a lent layer holds stays ahead of what was opened meanwhile"
    );
}

#[test]
fn a_row_runs_its_command_and_a_press_outside_dismisses_the_sheet() {
    let mut rt = mount(|s| s.confirm_cancel = true);
    tap(&mut rt, "pick-builder");
    settle(&mut rt);
    assert_eq!(rt.state.notice.as_deref(), Some("builder"));
    assert!(!has(&rt, &sheet_key()));

    let mut rt = mount(|s| s.confirm_cancel = true);
    rt.pointer_down(COMPACT.0 / 2.0, 80.0);
    rt.pointer_up(COMPACT.0 / 2.0, 80.0);
    settle(&mut rt);
    assert!(!rt.state.confirm_cancel, "a press on the scrim dismisses");
    assert!(!has(&rt, &sheet_key()));
}

#[test]
fn a_long_pull_dismisses_the_sheet_and_a_short_one_puts_it_back() {
    let mut rt = mount(|s| s.confirm_cancel = true);
    let rest = find(&rt, &sheet_key()).rect[1];
    drag_grabber(&mut rt, 40.0);
    assert!(rt.state.confirm_cancel, "a short pull keeps the sheet");
    assert!(!rt.state.overlay.is_pulling());
    assert!((find(&rt, &sheet_key()).rect[1] - rest).abs() < NEAR);
    drag_grabber(&mut rt, 320.0);
    assert!(!rt.state.confirm_cancel, "a long pull lets it go");
    assert!(!has(&rt, &sheet_key()));
}

#[test]
fn a_held_sheet_follows_the_finger() {
    let mut rt = mount(|s| s.confirm_cancel = true);
    let rest = find(&rt, &sheet_key()).rect[1];
    let (x, y) = rt
        .find(&format!("pick{SHEET_GRABBER_SUFFIX}"))
        .expect("the grabber");
    rt.touch(1, TouchPhase::Started, x, y, 0.0);
    rt.touch(1, TouchPhase::Moved, x, y + 100.0, 0.1);
    rt.frame(0.1);
    rt.frame(0.016);
    let held = find(&rt, &sheet_key()).rect[1];
    assert!(
        (held - rest - 100.0).abs() < NEAR,
        "the sheet is 100 points down under the finger, at {held} from {rest}"
    );
}

#[test]
fn the_sheet_rides_the_keyboard() {
    let mut rt = mount(|s| s.confirm_cancel = true);
    rt.set_keyboard_inset(300.0);
    settle(&mut rt);
    let last = find(&rt, "pick-reviewer");
    assert!(
        last.rect[1] + last.rect[3] <= COMPACT.1 - 300.0 + NEAR,
        "the last row is above the keyboard"
    );
}

#[test]
fn a_confirmation_is_a_centred_dialog_whose_answers_run() {
    let mut rt = mount(|s| s.listening = true);
    let dialog = find(&rt, "ask-dialog");
    assert_eq!(dialog.role, "dialog");
    let centre = dialog.rect[1] + dialog.rect[3] / 2.0;
    assert!(
        (centre - COMPACT.1 / 2.0).abs() < COMPACT.1 / 10.0,
        "the dialog is centred, at {centre}"
    );
    tap(&mut rt, "ask-cancel");
    settle(&mut rt);
    assert!(!rt.state.listening);
    assert_eq!(rt.state.notice, None);

    let mut rt = mount(|s| s.listening = true);
    tap(&mut rt, "ask-confirm");
    settle(&mut rt);
    assert_eq!(rt.state.notice.as_deref(), Some("deleted"));
    assert!(!has(&rt, "ask-dialog"));
}

#[test]
fn a_toast_shows_in_its_region_and_leaves_at_its_timeout() {
    let (mut state, _) = signed_in(COMPACT);
    let id = state
        .overlay
        .toast(ToastSpec::new(Tone::Success, "Schedule saved").timeout(1.0));
    let mut rt = run(state, COMPACT, false);
    rt.frame(0.1);
    let region = find(&rt, TOASTS_KEY);
    assert_eq!(region.role, "region");
    assert!(has(&rt, &format!("toast-{id}")));
    assert!(
        region.rect[1] + region.rect[3] <= COMPACT.1,
        "the toasts stay on screen"
    );
    settle(&mut rt);
    assert!(rt.state.overlay.toasts.is_empty(), "its time is up");
    assert!(!has(&rt, TOASTS_KEY));
}

#[test]
fn the_layer_stands_over_the_stack_and_under_the_drawer() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Approvals);
    state.overlay.toast(ToastSpec::new(Tone::Info, "Synced"));
    state.drawer.open();
    let mut rt = run(state, COMPACT, false);
    rt.frame(0.1);
    let order: Vec<String> = rt.elements().into_iter().filter_map(|e| e.key).collect();
    let at = |key: &str| {
        order
            .iter()
            .position(|k| k.ends_with(key))
            .unwrap_or_else(|| panic!("no {key} in {order:?}"))
    };
    assert!(at("nav-stack") < at(TOASTS_KEY), "over the stack");
    assert!(
        at(TOASTS_KEY) < at(&format!("{DRAWER_KEY}-drawer")),
        "under the drawer"
    );
}

#[test]
fn a_long_sheet_title_wraps_to_two_lines_and_is_cut_inside_the_sheet() {
    let one = find(&mount(|s| s.confirm_cancel = true), "sheet-title").rect;
    let rt = mount(|s| {
        s.confirm_cancel = true;
        s.steer = systemprompt_ui_phone::components::theme::rune::TextEdit::new(
            "Please read every open pull request in the platform repository and tell me which \
             ones touch the deploy pipeline, who owns each, and what is still blocking them \
             from being merged this week",
        );
    });
    let long = find(&rt, "sheet-title").rect;
    let sheet = find(&rt, &sheet_key()).rect;
    assert!(
        long[0] >= sheet[0] && long[0] + long[2] <= sheet[0] + sheet[2] + NEAR,
        "the title stays inside the sheet: {long:?} in {sheet:?}"
    );
    assert!(long[3] > one[3] + NEAR, "it wraps: {long:?} over {one:?}");
    assert!(
        long[3] <= one[3].mul_add(2.0, NEAR),
        "and stops at two lines: {long:?} over {one:?}"
    );
}
