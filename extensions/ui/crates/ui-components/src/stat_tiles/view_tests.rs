//! The tiles as drawn: every key at each size class, and a tile read whole.

use super::{Delta, DeltaTone, StatTiles, Tile};
use crate::locale::Locale;
use crate::row_editor::harness::{field, find, node, runtime, tokens};
use crate::size_class::SizeClass;
use crate::theme::rune::{Cx, El};

struct State {
    size: SizeClass,
}

fn tiles() -> StatTiles {
    StatTiles::new(
        "m",
        vec![
            Tile::new("a", "Requests", "1,204"),
            Tile::new("b", "Spend", "42").unit("USD").delta(Delta {
                change: 3.0,
                shown: "+3%".into(),
                tone: DeltaTone::Bad,
            }),
            Tile::new("c", "Users", "17"),
            Tile::new("d", "Errors", "0"),
            Tile::new("e", "Tokens", "9k"),
        ],
    )
}

fn view(state: &State, _: &mut Cx<State>) -> El {
    tiles().build(tokens(), state.size, Locale::En)
}

#[test]
fn every_tile_is_keyed_at_each_size_class() {
    for size in [SizeClass::Compact, SizeClass::Regular, SizeClass::Wide] {
        let rt = runtime(State { size }, view);
        let tree = rt.accessibility_json();
        assert!(find(&tree, "m").is_some(), "{size:?}");
        for i in 0..5 {
            assert!(
                find(&tree, &format!("m-tile-{i}")).is_some(),
                "{size:?} {i}"
            );
        }
    }
}

#[test]
fn a_tile_with_a_change_reads_whole() {
    let rt = runtime(
        State {
            size: SizeClass::Regular,
        },
        view,
    );
    let tree = rt.accessibility_json();
    assert_eq!(
        field(node(&tree, "m-tile-1"), "name"),
        Some("Spend. 42 USD, +3%, worse"),
        "{tree:#}"
    );
}

#[test]
fn the_change_chip_is_drawn_inside_its_tile() {
    let rt = runtime(
        State {
            size: SizeClass::Wide,
        },
        view,
    );
    let tree = rt.accessibility_json();
    assert!(find(&tree, "m-tile-1-delta").is_some(), "{tree:#}");
    assert!(find(&tree, "m-tile-0-delta").is_none());
}
