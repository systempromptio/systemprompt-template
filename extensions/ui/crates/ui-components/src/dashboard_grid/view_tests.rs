//! The grid as drawn: its cells keyed in rows at each size class.

use super::{DashboardGrid, GridCell, Span};
use crate::locale::Locale;
use crate::row_editor::harness::{field, find, node, runtime, tokens};
use crate::size_class::SizeClass;
use crate::theme::rune::{Cx, El, text};

struct State {
    size: SizeClass,
    locale: Locale,
}

fn cell(key: &str, title: Option<&str>, span: Span) -> GridCell {
    GridCell {
        key: key.into(),
        title: title.map(Into::into),
        span,
        body: text(format!("body {key}")).key(format!("{key}-body")),
    }
}

fn view(state: &State, _: &mut Cx<State>) -> El {
    DashboardGrid::new("d")
        .cell(cell("c0", Some("Traffic"), Span::Two))
        .cell(cell("c1", None, Span::One))
        .cell(cell("c2", Some("Cost"), Span::Full))
        .build(tokens(), state.size, state.locale)
}

#[test]
fn every_cell_is_drawn_at_each_size_class() {
    for size in [SizeClass::Compact, SizeClass::Regular, SizeClass::Wide] {
        let rt = runtime(
            State {
                size,
                locale: Locale::En,
            },
            view,
        );
        let tree = rt.accessibility_json();
        assert!(find(&tree, "d").is_some(), "{size:?}");
        for key in ["c0", "c1", "c2"] {
            assert!(find(&tree, key).is_some(), "{size:?} {key}");
            assert!(
                find(&tree, &format!("{key}-body")).is_some(),
                "{size:?} {key}"
            );
        }
    }
}

#[test]
fn wide_places_two_rows_and_compact_three() {
    let wide = runtime(
        State {
            size: SizeClass::Wide,
            locale: Locale::En,
        },
        view,
    );
    let tree = wide.accessibility_json();
    assert!(find(&tree, "d-row-1").is_some());
    assert!(find(&tree, "d-row-2").is_none());
    let compact = runtime(
        State {
            size: SizeClass::Compact,
            locale: Locale::En,
        },
        view,
    );
    assert!(find(&compact.accessibility_json(), "d-row-2").is_some());
}

#[test]
fn the_grid_is_named_in_the_locale() {
    let rt = runtime(
        State {
            size: SizeClass::Regular,
            locale: Locale::Fr,
        },
        view,
    );
    let tree = rt.accessibility_json();
    assert_eq!(field(node(&tree, "d"), "name"), Some("Tableau de bord"));
}
