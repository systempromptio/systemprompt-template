use systemprompt_ui_components::code::CodeBlock;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::theme::rune::motion_gate::{self, AllowRow, Job, Run};
use systemprompt_ui_components::theme::rune::{Cx, El, col};

use crate::{STEP, info, record, runtime, scheme_tokens, tap};

const SOURCE: &str = "fn main() { let greeting = \"a line long enough to wrap inside a narrow block of code\"; println!(\"{greeting}\"); }";

#[derive(Default)]
struct State {
    rows: Vec<u32>,
    next: u32,
    wrap: bool,
}

impl State {
    fn seeded() -> Self {
        Self {
            rows: vec![0, 1, 2],
            next: 3,
            wrap: false,
        }
    }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = scheme_tokens(cx);
    let add = ListRow::new("add", "Add a row")
        .on_press(|s: &mut State| {
            s.rows.insert(0, s.next);
            s.next += 1;
        })
        .build(t);
    let remove = ListRow::new("remove", "Remove the first row")
        .on_press(|s: &mut State| {
            if !s.rows.is_empty() {
                s.rows.remove(0);
            }
        })
        .build(t);
    let wrap = ListRow::new("wrap", "Wrap code")
        .on_press(|s: &mut State| s.wrap = !s.wrap)
        .build(t);
    let rows = s
        .rows
        .iter()
        .map(|i| ListRow::new(format!("item-{i}"), format!("Session {i}")).build(t));
    let code = CodeBlock::new("code", SOURCE)
        .language("rust")
        .wrap(s.wrap)
        .view(t, |_: &mut State| {});
    col()
        .w(t.layout.space.xxxl * 6.0)
        .padding(t.layout.space.md)
        .child(add)
        .child(remove)
        .child(wrap)
        .child(col().key("list").w_full().children(rows))
        .child(code)
}

// Why: a list's rows are not in section 4 of the native bar: an inserted
// row and the rows it moves land in the frame after the change (N1).
#[test]
fn an_inserted_row_and_the_rows_below_it_land_at_once() {
    let mut rt = runtime(State::seeded(), view);
    let before = info(&rt, "item-0").expect("first row").rect[1];
    tap(&mut rt, "add");
    rt.frame(STEP);
    let fresh = info(&rt, "item-3").expect("the new row mounts");
    assert!(
        fresh.opacity > 0.999,
        "the new row faded in from {}",
        fresh.opacity
    );
    let landed = info(&rt, "item-0").expect("first row").rect[1];
    for _ in 0..60 {
        rt.frame(STEP);
    }
    let after = info(&rt, "item-0").expect("first row").rect[1];
    assert!(after > before, "the old first row did not move down");
    assert!(
        (landed - after).abs() < 1e-3,
        "the old first row travelled to its new place"
    );
}

fn cell(script: fn(&mut Run<State>)) -> Job {
    Box::new(move || record(State::seeded(), view, script))
}

// Why: wrapped lines take their new shape at once (the code component marks
// the text instant_changes); the block around them moves to its new height
// on the disclosure motion.
const ALLOW: &[AllowRow] = &[AllowRow::new(
    "jump",
    "code-source",
    "code/wrap",
    "the lines rewrap at once by design while the block's height springs",
)
.max(4)];

#[test]
fn row_insert_and_remove_and_code_wrap_pass_the_motion_gate() {
    motion_gate::gate_rows(
        vec![
            (
                "list-row/insert".into(),
                cell(|r| {
                    r.act("add", |rt| tap(rt, "add"));
                    r.play(1.0);
                }),
            ),
            (
                "list-row/remove".into(),
                cell(|r| {
                    r.act("remove", |rt| tap(rt, "remove"));
                    r.play(1.0);
                }),
            ),
            (
                "code/wrap".into(),
                cell(|r| {
                    r.act("wrap", |rt| tap(rt, "wrap"));
                    r.play(1.0);
                    r.act("unwrap", |rt| tap(rt, "wrap"));
                    r.play(1.0);
                }),
            ),
        ],
        ALLOW,
    );
}
