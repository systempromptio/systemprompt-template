#![expect(clippy::expect_used, reason = "a test helper fails by panicking")]
use systemprompt_ui_components::button::ButtonProps;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::theme::rune::motion_gate::{self, AllowRow, Job, Run};
use systemprompt_ui_components::theme::rune::{Cx, El, col};

use crate::{STEP, info, record, runtime, scheme_tokens};

#[derive(Default)]
struct State {
    pressed: u32,
}

fn view(_: &State, cx: &mut Cx<State>) -> El {
    let t = scheme_tokens(cx);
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

// Why: a press is a darker tone, never a scale or an offset (native bar,
// N2): the pressable keeps its size and place on every frame it is held.
#[test]
fn a_held_press_neither_shrinks_nor_moves_the_pressable() {
    for key in ["save", "row"] {
        let mut rt = runtime(State::default(), view);
        let rest = info(&rt, key).expect("shown");
        let (x, y) = rt.find(key).expect("laid out");
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        for _ in 0..20 {
            rt.frame(STEP);
            let held = info(&rt, key).expect("shown");
            assert!(
                (held.scale - 1.0).abs() < 1e-3,
                "{key} scaled: {}",
                held.scale
            );
            assert_eq!(held.rect, rest.rect, "{key} moved while held");
        }
        rt.pointer_up(x, y);
    }
}

// Why: hover is a colour change over Fluent's `fast` (N2): within six
// frames (83 ms and a frame) of the pointer arriving the highlight is whole.
#[test]
fn hover_lands_within_fast() {
    for key in ["save", "row"] {
        let mut rt = runtime(State::default(), view);
        let (x, y) = rt.find(key).expect("laid out");
        rt.pointer_move(x, y);
        for _ in 0..6 {
            rt.frame(STEP);
        }
        let root = info(&rt, key).expect("shown").path;
        let lit: Vec<f32> = rt
            .elements()
            .iter()
            .filter(|e| e.path.starts_with(&root) && e.hover > 0.0)
            .map(|e| e.hover)
            .collect();
        assert!(!lit.is_empty(), "{key} shows no hover");
        assert!(
            lit.iter().all(|h| *h > 0.999),
            "{key} eased its hover: {lit:?}"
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
