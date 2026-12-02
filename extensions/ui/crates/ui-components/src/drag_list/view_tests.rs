//! The reorderable list drawn: `DynWork`'s filmstrip and Drive order (a
//! pointer drag showing where the item lands, Alt with an arrow moving the
//! focused item, a move menu, both stopping at the ends), and its empty,
//! disabled and horizontal states.

use super::{Axis, DragItem, DragList, DragState, move_item};
use crate::locale::Locale;
use crate::row_editor::harness::{
    alt, click, drag, element, field, find, focus, has, key, node, runtime, tokens,
};
use crate::theme::rune::{Cx, El, Key, text};

struct State {
    items: Vec<&'static str>,
    drag: DragState,
    axis: Axis,
    disabled: bool,
    locale: Locale,
    reduced: bool,
}

impl State {
    fn new(items: &[&'static str]) -> Self {
        Self {
            items: items.to_vec(),
            drag: DragState::default(),
            axis: Axis::Vertical,
            disabled: false,
            locale: Locale::En,
            reduced: false,
        }
    }
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let t = tokens();
    let mut layer = Vec::new();
    let mut list = DragList::new(
        "slides",
        "Slides",
        |s: &mut State| &mut s.drag,
        |s: &mut State, from, to| {
            move_item(&mut s.items, from, to);
        },
    )
    .axis(s.axis)
    .locale(s.locale)
    .size_class(crate::size_class::SizeClass::Regular)
    .disabled(s.disabled)
    .reduced_motion(s.reduced);
    for name in &s.items {
        list = list.item(DragItem {
            id: (*name).to_owned(),
            label: (*name).to_owned(),
            body: text(*name),
        });
    }
    let list = list.build(t, &s.drag, &mut layer);
    crate::theme::rune_kit::root(list, layer)
}

#[test]
fn alt_with_an_arrow_moves_the_focused_item_and_stops_at_the_ends() {
    let mut rt = runtime(State::new(&["a", "b", "c"]), view);
    focus(&mut rt, "slides-item-a");
    alt(&mut rt, Key::Down);
    assert_eq!(rt.state.items, ["b", "a", "c"]);
    alt(&mut rt, Key::Down);
    alt(&mut rt, Key::Down);
    assert_eq!(rt.state.items, ["b", "c", "a"], "the last place holds");
    key(&mut rt, Key::Down);
    assert_eq!(
        rt.state.items,
        ["b", "c", "a"],
        "an arrow alone moves nothing"
    );
    alt(&mut rt, Key::Up);
    assert_eq!(rt.state.items, ["b", "a", "c"]);
}

#[test]
fn a_filmstrip_moves_along_its_row() {
    let mut state = State::new(&["a", "b"]);
    state.axis = Axis::Horizontal;
    let mut rt = runtime(state, view);
    focus(&mut rt, "slides-item-b");
    alt(&mut rt, Key::Down);
    assert_eq!(rt.state.items, ["a", "b"], "the cross axis moves nothing");
    alt(&mut rt, Key::Left);
    assert_eq!(rt.state.items, ["b", "a"]);
}

#[test]
fn a_drag_shows_where_it_lands_and_drops_there() {
    let mut rt = runtime(State::new(&["a", "b", "c"]), view);
    let pitch = element(&rt, "slides-item-b")
        .map(|e| e.rect[1])
        .unwrap_or_default()
        - element(&rt, "slides-item-a")
            .map(|e| e.rect[1])
            .unwrap_or_default();
    let end = drag(&mut rt, "slides-item-a", (0.0, pitch * 2.0), false);
    assert_eq!(rt.state.drag.landing(), Some(2));
    assert!(element(&rt, "slides-drop").is_some(), "the drop line shows");
    rt.pointer_up(end.0, end.1);
    crate::row_editor::harness::settle(&mut rt);
    assert_eq!(rt.state.items, ["b", "c", "a"]);
    assert!(element(&rt, "slides-drop").is_none());
}

#[test]
fn the_move_menu_moves_and_its_ends_are_off() {
    let mut rt = runtime(State::new(&["a", "b", "c"]), view);
    click(&mut rt, "slides-move-0");
    let tree = rt.accessibility_json();
    assert!(has(node(&tree, "slides-0-earlier"), "disabled"), "{tree:#}");
    assert!(has(node(&tree, "slides-0-first"), "disabled"));
    click(&mut rt, "slides-0-last");
    assert_eq!(rt.state.items, ["b", "c", "a"]);
    assert_eq!(rt.state.drag.menu(), None);
}

#[test]
fn an_empty_list_says_so_and_a_disabled_one_takes_no_move() {
    let rt = runtime(State::new(&[]), view);
    assert!(find(&rt.accessibility_json(), "slides-empty").is_some());
    let mut state = State::new(&["a", "b"]);
    state.disabled = true;
    let mut rt = runtime(state, view);
    assert!(has(
        node(&rt.accessibility_json(), "slides-item-a"),
        "disabled"
    ));
    drag(&mut rt, "slides-item-a", (0.0, 200.0), true);
    assert_eq!(rt.state.items, ["a", "b"]);
}

#[test]
fn the_move_menu_is_named_in_the_locale() {
    let mut state = State::new(&["a"]);
    state.locale = Locale::Fr;
    let rt = runtime(state, view);
    let tree = rt.accessibility_json();
    assert_eq!(
        field(node(&tree, "slides-move-0"), "name"),
        Some("Déplacer a")
    );
}
