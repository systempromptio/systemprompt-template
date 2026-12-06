use systemprompt_artifact_wire::Column;
use systemprompt_ui_components::table::DataTable;
use systemprompt_ui_components::theme::rune::{Cx, El, Key, col};

use crate::{click, element, focused, hover, inside, key, runtime, scheme_tokens};

#[derive(Default)]
struct State {
    picked: Option<usize>,
    presses: u32,
}

fn table(selected: Option<usize>) -> DataTable {
    let columns = vec![
        Column::new("region", "Region", false),
        Column::new("revenue", "Revenue (USD)", true),
    ];
    let rows = [("North", "1200"), ("South", "860"), ("East", "990")]
        .iter()
        .map(|(a, b)| vec![(*a).to_owned(), (*b).to_owned()])
        .collect();
    DataTable::new("table", "Revenue by region")
        .columns(columns)
        .rows(rows)
        .selected(selected)
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = scheme_tokens(cx);
    col().key("pane").w_full().child(
        table(s.picked)
            .on_row_press(|s: &mut State, r: usize| {
                s.picked = Some(r);
                s.presses += 1;
            })
            .build(t),
    )
}

fn inert(_: &State, cx: &mut Cx<State>) -> El {
    let t = scheme_tokens(cx);
    col().key("pane").w_full().child(table(None).build(t))
}

#[test]
fn the_table_fits_a_phone_width() {
    let rt = runtime(State::default(), view);
    inside(&rt, "pane", &["table", "table-scroll"]);
}

#[test]
fn a_press_selects_the_row_and_moves_focus_to_it() {
    let mut rt = runtime(State::default(), view);
    click(&mut rt, "table-row-2");
    assert_eq!(rt.state.picked, Some(2));
    assert_eq!(focused(&rt).as_deref(), Some("table-row-2"));
    let t = crate::scheme_tokens_static();
    assert_eq!(
        element(&rt, "table-row-2").fill,
        t.colors.interaction_selected
    );
}

#[test]
fn tab_and_arrows_reach_the_rows_and_enter_presses_one() {
    let mut rt = runtime(State::default(), view);
    key(&mut rt, Key::Tab);
    assert_eq!(focused(&rt).as_deref(), Some("table-row-0"));
    key(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some("table-row-1"));
    key(&mut rt, Key::Enter);
    assert_eq!(rt.state.picked, Some(1));
    assert_eq!(rt.state.presses, 1);
}

#[test]
fn a_pressable_row_takes_the_hover_overlay() {
    let mut rt = runtime(State::default(), view);
    hover(&mut rt, "table-row-0");
    assert!(element(&rt, "table-row-0").hover > 0.0);
}

#[test]
fn rows_without_a_handler_stay_inert() {
    let mut rt = runtime(State::default(), inert);
    assert!(!element(&rt, "table-row-0").focusable);
    key(&mut rt, Key::Tab);
    assert_ne!(focused(&rt).as_deref(), Some("table-row-0"));
}
