#![expect(clippy::expect_used, reason = "a test helper fails by panicking")]
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::indicators::Spinner;
use systemprompt_ui_components::theme::rune::motion_gate::{self, AllowRow, Job, Run};
use systemprompt_ui_components::theme::rune::{Cx, El, col};

use crate::{record, scheme_tokens};

#[derive(Default)]
struct State {
    busy: bool,
    selected: bool,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = scheme_tokens(cx);
    col()
        .padding(t.layout.space.xl)
        .gap(t.layout.space.md)
        .child(
            ButtonProps::new("approve", "Approve")
                .kind(ButtonKind::Primary)
                .busy(s.busy)
                .view(t, |s: &mut State| s.busy = true),
        )
        .child(
            Chip::new("filter", "Decisions")
                .size(ChipSize::Md)
                .selected(s.selected)
                .on_press(|s: &mut State| s.selected = !s.selected)
                .build(t),
        )
        .child(Spinner::new().label("Loading").build(t).key("spinner"))
}

fn tap(key: &'static str) -> Job {
    Box::new(move || {
        record(State::default(), view, |r: &mut Run<State>| {
            r.act("press", |rt| {
                let (x, y) = rt.find(key).expect("laid out");
                rt.pointer_move(x, y);
                rt.pointer_down(x, y);
                rt.pointer_up(x, y);
            });
            r.play(1.5);
        })
    })
}

fn spin() -> Job {
    Box::new(|| {
        record(State::default(), view, |r: &mut Run<State>| {
            r.play(2.0);
        })
    })
}

const ALLOW: &[AllowRow] = &[];

#[test]
fn going_busy_choosing_a_chip_and_a_turning_spinner_pass_the_motion_gate() {
    motion_gate::gate_rows(
        vec![
            ("button/go-busy".into(), tap("approve")),
            ("chip/select".into(), tap("filter")),
            ("spinner/turn".into(), spin()),
        ],
        ALLOW,
    );
}
