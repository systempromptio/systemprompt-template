//! The card grid drawn: `DynWork`'s Drive grid (columns from a minimum
//! width, a drag that shows where a card lands, Alt with an arrow moving a
//! card along a line and a line at a time, stopping at the ends), and its
//! empty, loading and fixed states.

use super::{CardGrid, GridCard};
use crate::drag_list::{DragState, move_item};
use crate::locale::Locale;
use crate::row_editor::harness::{
    alt, busy, drag, element, field, find, focus, node, runtime, tokens,
};
use crate::theme::rune::{Cx, El, Key, text};

struct State {
    cards: Vec<&'static str>,
    drag: DragState,
    width: f32,
    busy: bool,
    fixed: bool,
}

impl State {
    fn new(cards: &[&'static str], width: f32) -> Self {
        Self {
            cards: cards.to_vec(),
            drag: DragState::default(),
            width,
            busy: false,
            fixed: false,
        }
    }
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let t = tokens();
    let min = t.layout.space.xxl * 4.0;
    let mut grid = CardGrid::new("drive", "Files", s.width, min)
        .locale(Locale::Nl)
        .busy(s.busy)
        .reduced_motion(true);
    if !s.fixed {
        grid = grid.reorder(
            |s: &mut State| &mut s.drag,
            |s: &mut State, from, to| {
                move_item(&mut s.cards, from, to);
            },
        );
    }
    for name in &s.cards {
        grid = grid.card(GridCard {
            id: (*name).to_owned(),
            label: (*name).to_owned(),
            body: text(*name),
        });
    }
    grid.build(t, &s.drag)
}

fn rect(rt: &crate::theme::rune::Runtime<State>, key: &str) -> [f32; 4] {
    element(rt, key).map(|e| e.rect).unwrap_or_default()
}

#[test]
fn columns_follow_the_width() {
    let rt = runtime(State::new(&["a", "b", "c", "d"], 600.0), view);
    let (a, b) = (rect(&rt, "drive-card-a"), rect(&rt, "drive-card-b"));
    assert!(
        (a[1] - b[1]).abs() < 0.5,
        "a and b share a line: {a:?} {b:?}"
    );
    let rt = runtime(State::new(&["a", "b"], 200.0), view);
    let (a, b) = (rect(&rt, "drive-card-a"), rect(&rt, "drive-card-b"));
    assert!(b[1] > a[1], "one column: {a:?} {b:?}");
}

#[test]
fn alt_arrows_move_along_a_line_and_by_a_line_and_stop_at_the_ends() {
    let mut rt = runtime(State::new(&["a", "b", "c", "d"], 600.0), view);
    let t = tokens();
    let count = super::columns(600.0, t.layout.space.xxl * 4.0, t.layout.space.md).0;
    focus(&mut rt, "drive-card-a");
    alt(&mut rt, Key::Left);
    assert_eq!(rt.state.cards, ["a", "b", "c", "d"], "the first card holds");
    alt(&mut rt, Key::Right);
    assert_eq!(rt.state.cards, ["b", "a", "c", "d"]);
    if count < 4 {
        focus(&mut rt, "drive-card-b");
        alt(&mut rt, Key::Down);
        assert_eq!(rt.state.cards.iter().position(|c| *c == "b"), Some(count));
    }
}

#[test]
fn a_drag_shows_its_landing_and_drops_there() {
    let mut rt = runtime(State::new(&["a", "b", "c"], 600.0), view);
    let (a, b) = (rect(&rt, "drive-card-a"), rect(&rt, "drive-card-b"));
    let end = drag(&mut rt, "drive-card-a", (b[0] - a[0], 0.0), false);
    assert_eq!(rt.state.drag.landing(), Some(1));
    assert!(element(&rt, "drive-drop").is_some());
    rt.pointer_up(end.0, end.1);
    crate::row_editor::harness::settle(&mut rt);
    assert_eq!(rt.state.cards, ["b", "a", "c"]);
}

#[test]
fn empty_loading_and_fixed_grids() {
    let rt = runtime(State::new(&[], 600.0), view);
    let tree = rt.accessibility_json();
    assert_eq!(
        field(node(&tree, "drive-quiet"), "name"),
        Some("Hier staat nog niets")
    );
    let mut loading = State::new(&["a"], 600.0);
    loading.busy = true;
    let rt = runtime(loading, view);
    let tree = rt.accessibility_json();
    assert!(busy(&rt, "drive"));
    assert!(find(&tree, "drive-card-a").is_none());
    let mut fixed = State::new(&["a", "b"], 600.0);
    fixed.fixed = true;
    let mut rt = runtime(fixed, view);
    assert!(!element(&rt, "drive-card-a").is_some_and(|e| e.focusable));
    drag(&mut rt, "drive-card-a", (300.0, 0.0), true);
    assert_eq!(rt.state.cards, ["a", "b"]);
}
