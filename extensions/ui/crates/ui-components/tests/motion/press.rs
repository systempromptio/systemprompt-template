use systemprompt_ui_components::button::ButtonProps;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::theme::rune::motion_gate::{self, AllowRow, Job, Run};
use systemprompt_ui_components::theme::rune::{Cx, El, col};

use crate::{STEP, info, record, runtime, tokens};

#[derive(Default)]
struct State {
    pressed: u32,
}

fn view(_: &State, cx: &mut Cx<State>) -> El {
    let t = tokens(cx);
    col()
        .padding(t.layout.space.xl)
        .gap(t.layout.space.md)
        .child(ButtonProps::new("save", "Save").view(t, |s: &mut State| s.pressed += 1))
        .child(
            ListRow::new("row", "Inbox")
                .on_press(|s: &mut State| s.pressed += 1)
                .build(t),
        )
}

fn scale_while_held(reduced: bool, key: &str) -> (f32, f32) {
    let mut rt = runtime(State::default(), view);
    rt.set_system_reduced_motion(reduced);
    let (x, y) = rt.find(key).expect("laid out");
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    for _ in 0..20 {
        rt.frame(STEP);
    }
    let held = info(&rt, key).expect("shown").scale;
    rt.pointer_up(x, y);
    for _ in 0..60 {
        rt.frame(STEP);
    }
    (held, info(&rt, key).expect("shown").scale)
}

#[test]
fn a_held_press_shrinks_the_pressable_and_release_springs_it_back() {
    for key in ["save", "row"] {
        let (held, after) = scale_while_held(false, key);
        assert!(held < 0.99, "{key} did not answer the press: {held}");
        assert!(
            (after - 1.0).abs() < 1e-3,
            "{key} did not come back: {after}"
        );
    }
}

#[test]
fn under_reduced_motion_a_press_does_not_scale() {
    for key in ["save", "row"] {
        let (held, _) = scale_while_held(true, key);
        assert!(
            (held - 1.0).abs() < 1e-3,
            "{key} scaled under reduced motion"
        );
    }
}

fn press(key: &'static str) -> Job {
    Box::new(move || {
        record(State::default(), view, |r: &mut Run<State>| {
            r.act("press", |rt| {
                let (x, y) = rt.find(key).expect("laid out");
                rt.pointer_move(x, y);
                rt.pointer_down(x, y);
            });
            r.play(0.3);
            r.act("release", |rt| {
                let (x, y) = rt.find(key).expect("laid out");
                rt.pointer_up(x, y);
            });
            r.play(1.0);
        })
    })
}

const ALLOW: &[AllowRow] = &[];

#[test]
fn press_and_release_pass_the_motion_gate() {
    motion_gate::gate_rows(
        vec![
            ("button/press".into(), press("save")),
            ("list-row/press".into(), press("row")),
        ],
        ALLOW,
    );
}
