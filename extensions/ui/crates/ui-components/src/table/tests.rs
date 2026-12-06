//! The table view drawn: column titles with a sorted column's direction and
//! its sort intent, text and element cells, selection by checkbox or press,
//! activation by double press and Enter apart from selection, the compact
//! layout dropping secondary columns, and the string table unchanged.

use systemprompt_artifact_wire::Column;

use super::{
    Cell, ColumnPriority, ColumnWidth, DataTable, SortDirection, TableView, ViewColumn, ViewRow,
};
use crate::locale::Locale;
use crate::row_editor::harness::{
    click, element, field, find, focus, focused, key, node, runtime, settle, tokens,
};
use crate::size_class::SizeClass;
use crate::theme::rune::{Cx, El, Key, text};

#[derive(Default)]
struct State {
    picked: Vec<String>,
    opened: Vec<String>,
    sorted: Vec<String>,
    all: usize,
    compact: bool,
    empty: bool,
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let t = tokens();
    let wide = t.layout.space.xxl * 3.0;
    let columns = vec![
        ViewColumn::new("name", "Name", ColumnWidth::Flex(1.0))
            .sorted(Some(SortDirection::Ascending)),
        ViewColumn::new("owner", "Owner", ColumnWidth::Fixed(wide))
            .priority(ColumnPriority::Secondary),
        ViewColumn::new("size", "Size", ColumnWidth::Fixed(wide))
            .numeric()
            .sortable(),
    ];
    let mut table = TableView::new("files", "Files")
        .columns(columns)
        .locale(Locale::Nl)
        .size_class(if s.compact {
            SizeClass::Compact
        } else {
            SizeClass::Regular
        })
        .on_select(|s: &mut State, id: &str| s.picked.push(id.to_owned()))
        .on_select_all(|s: &mut State| s.all += 1)
        .on_activate(|s: &mut State, id: &str| s.opened.push(id.to_owned()))
        .on_sort(|s: &mut State, column: &str| s.sorted.push(column.to_owned()));
    if !s.empty {
        for name in ["plan", "budget"] {
            table = table.row(
                ViewRow::new(name, name)
                    .selected(s.picked.iter().any(|p| p == name))
                    .cell(Cell::element(name, text(name).key(format!("glyph-{name}"))))
                    .cell("Ada")
                    .cell("12"),
            );
        }
    }
    table.build(t)
}

#[test]
fn the_header_names_a_sorted_column_and_a_press_sorts() {
    let mut rt = runtime(State::default(), view);
    let tree = rt.accessibility_json();
    assert_eq!(
        field(node(&tree, "files-head-0"), "name"),
        Some("Name, oplopend gesorteerd")
    );
    assert!(element(&rt, "files-head-0-sort").is_some());
    assert!(element(&rt, "files-head-2-sort").is_none());
    click(&mut rt, "files-head-2");
    assert_eq!(rt.state.sorted, ["size"]);
}

#[test]
fn cells_hold_text_and_elements() {
    let rt = runtime(State::default(), view);
    let tree = rt.accessibility_json();
    assert!(element(&rt, "glyph-plan").is_some());
    assert_eq!(
        field(node(&tree, "files-cell-plan-0"), "name"),
        Some("plan")
    );
    assert_eq!(field(node(&tree, "files-cell-plan-2"), "name"), Some("12"));
}

#[test]
fn the_checkbox_is_labelled_and_paints_no_words() {
    let mut rt = runtime(State::default(), view);
    let tree = rt.accessibility_json();
    assert_eq!(
        field(node(&tree, "files-select-plan"), "name"),
        Some("Selecteer plan")
    );
    click(&mut rt, "files-select-plan");
    assert_eq!(rt.state.picked, ["plan"]);
    assert_eq!(rt.state.opened.len(), 0);
    click(&mut rt, "files-select-all");
    assert_eq!(rt.state.all, 1);
}

#[test]
fn a_press_selects_and_a_double_press_or_enter_opens() {
    let mut rt = runtime(State::default(), view);
    click(&mut rt, "files-cell-budget-2");
    assert_eq!(rt.state.picked, ["budget"]);
    assert_eq!(rt.state.opened.len(), 0);
    let (x, y) = rt.find("files-cell-plan-2").expect("plan is laid out");
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    assert_eq!(rt.state.opened, ["plan"]);
    focus(&mut rt, "files-row-budget");
    key(&mut rt, Key::Enter);
    assert_eq!(rt.state.opened, ["plan", "budget"]);
}

#[test]
fn arrows_move_between_rows_space_selects_and_enter_only_opens() {
    let mut rt = runtime(State::default(), view);
    focus(&mut rt, "files-row-plan");
    key(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some("files-row-budget"));
    key(&mut rt, Key::Text(" ".to_owned()));
    assert_eq!(rt.state.picked, ["budget"]);
    key(&mut rt, Key::Enter);
    assert_eq!(rt.state.opened, ["budget"]);
    assert_eq!(rt.state.picked, ["budget"]);
    key(&mut rt, Key::Up);
    assert_eq!(focused(&rt).as_deref(), Some("files-row-plan"));
}

#[test]
fn compact_drops_the_secondary_columns() {
    let rt = runtime(State::default(), view);
    assert!(element(&rt, "files-head-1").is_some());
    let rt = runtime(
        State {
            compact: true,
            ..State::default()
        },
        view,
    );
    assert!(element(&rt, "files-head-1").is_none());
    assert!(element(&rt, "files-cell-plan-1").is_none());
    assert!(element(&rt, "files-cell-plan-2").is_some());
}

#[test]
fn an_empty_table_says_so() {
    let rt = runtime(
        State {
            empty: true,
            ..State::default()
        },
        view,
    );
    let tree = rt.accessibility_json();
    assert!(find(&tree, "files-row-plan").is_none());
    assert!(element(&rt, "files-empty").is_some());
}

fn strings(_: &(), _: &mut Cx<()>) -> El {
    DataTable::new("seo", "Pages")
        .columns(vec![
            Column::new("page", "Page", false),
            Column::new("views", "Views", true),
        ])
        .rows(vec![vec!["/".to_owned(), "12".to_owned()]])
        .build(tokens())
}

#[test]
fn the_string_table_is_unchanged() {
    let rt = runtime((), strings);
    let tree = rt.accessibility_json();
    assert_eq!(field(node(&tree, "seo-cell-0-1"), "name"), Some("12"));
}
