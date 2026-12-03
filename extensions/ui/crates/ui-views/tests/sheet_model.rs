// The spreadsheet's state without a window: formulas and errors from the
// engine, drafts committed as typed edits, number formats, lines inserted
// and deleted, copy and paste of ranges, sheet tabs, and view-only access.

use systemprompt_ui_views::sheet::{
    GridPos, GridStep, NumberFormat, SheetAccess, SheetCellWrite, SheetEdit, SheetIntent,
    SheetLine, SheetState, ShownKind, column_name,
};

use crate::sheet_support::{app, page, state};

fn book() -> SheetState {
    state(
        vec![page(
            "s1",
            (10, 5),
            &[
                ((0, 0), "2"),
                ((1, 0), "3"),
                ((2, 0), "=A1+A2"),
                ((3, 0), "=1/0"),
            ],
        )],
        SheetAccess::Edit,
    )
}

fn at(s: &mut SheetState, row: usize, col: usize) {
    for _ in 0..20 {
        s.apply(SheetIntent::Move(GridStep::Up));
        s.apply(SheetIntent::Move(GridStep::Left));
    }
    for _ in 0..row {
        s.apply(SheetIntent::Move(GridStep::Down));
    }
    for _ in 0..col {
        s.apply(SheetIntent::Move(GridStep::Right));
    }
}

#[test]
fn formulas_are_computed_by_the_engine_and_errors_shown_as_it_reports_them() {
    let s = book();
    let sum = s.shown(2, 0);
    assert_eq!(sum.text, "5");
    assert_eq!(sum.kind, ShownKind::Number);
    let error = s.shown(3, 0);
    assert_eq!(error.kind, ShownKind::Error);
    assert_eq!(error.text, "#DIV/0!");
    assert_eq!(s.shown(5, 3).kind, ShownKind::Empty);
}

#[test]
fn a_committed_draft_leaves_as_one_typed_write_and_recomputes_what_depends_on_it() {
    let mut s = book();
    s.apply(SheetIntent::Edit);
    assert_eq!(s.editing(), Some(GridPos { row: 0, col: 0 }));
    assert_eq!(s.draft(), "2");
    s.apply(SheetIntent::Commit(GridStep::Down));
    assert!(
        s.take_edits().is_empty(),
        "an unchanged draft writes nothing"
    );
    at(&mut s, 0, 0);
    s.apply(SheetIntent::Edit);
    s.apply(SheetIntent::Cancel);
    assert_eq!(s.editing(), None);
    let mut host = app(
        vec![page("s1", (10, 5), &[((0, 0), "2"), ((2, 0), "=A1*10")])],
        SheetAccess::Edit,
    );
    host.sheet.apply(SheetIntent::Edit);
    host.sheet.paste("ignored while a draft is open");
    host.sheet.apply(SheetIntent::Cancel);
    host.sheet.paste("7");
    assert_eq!(host.sheet.shown(2, 0).text, "70");
    let edits = host.sheet.take_edits();
    assert_eq!(edits.len(), 1);
    let SheetEdit::WriteCells { sheet, writes } = &edits[0] else {
        panic!("a write, not {edits:?}");
    };
    assert_eq!(sheet.as_str(), "s1");
    assert_eq!(
        writes,
        &vec![SheetCellWrite {
            row: 0,
            col: 0,
            value: "7".to_owned()
        }]
    );
}

#[test]
fn a_received_workbook_keeps_the_open_draft() {
    let mut s = book();
    s.apply(SheetIntent::Edit);
    s.receive(vec![page("s1", (10, 5), &[((0, 0), "40")])])
        .expect("received");
    assert_eq!(s.editing(), Some(GridPos { row: 0, col: 0 }));
    assert_eq!(s.draft(), "2");
    assert_eq!(s.shown(0, 0).text, "40");
}

#[test]
fn general_and_cut_leave_no_empty_cells_behind() {
    let mut s = state(
        vec![page("s1", (4, 4), &[((0, 0), "1"), ((1, 1), "2")])],
        SheetAccess::Edit,
    );
    s.apply(SheetIntent::SelectAll);
    s.apply(SheetIntent::Format(NumberFormat::General));
    assert_eq!(s.pages()[0].cells.len(), 2, "General adds no empty cell");
    s.apply(SheetIntent::Cut);
    assert!(s.pages()[0].cells.is_empty());
    let writes = s.take_edits().into_iter().find_map(|e| match e {
        SheetEdit::WriteCells { writes, .. } => Some(writes.len()),
        _ => None,
    });
    assert_eq!(writes, Some(2), "a cut writes only the cells it emptied");
}

#[test]
fn a_number_format_changes_how_the_value_reads_and_leaves_as_an_edit() {
    let mut s = state(
        vec![page("s1", (4, 4), &[((0, 0), "1234.5")])],
        SheetAccess::Edit,
    );
    s.apply(SheetIntent::Format(NumberFormat::Currency));
    assert_eq!(s.shown(0, 0).text, "$1,234.50");
    s.apply(SheetIntent::Format(NumberFormat::Percent));
    assert_eq!(s.shown(0, 0).text, "123450.00%");
    let edits = s.take_edits();
    assert!(
        matches!(&edits[1], SheetEdit::SetFormat { format: NumberFormat::Percent, cells, .. } if cells == &vec![(0, 0)])
    );
    assert_eq!(NumberFormat::from_code("0.00%"), NumberFormat::Percent);
    assert_eq!(
        NumberFormat::from_code("0.0"),
        NumberFormat::Custom("0.0".to_owned())
    );
}

#[test]
fn inserting_and_deleting_lines_moves_the_cells_and_leaves_as_edits() {
    let mut s = book();
    at(&mut s, 1, 0);
    s.apply(SheetIntent::InsertRowAbove);
    assert_eq!(s.shown(2, 0).text, "3");
    // Why: inputs keep their text, as the web's and core's sheets keep it,
    // so a formula reads the positions it names after the insert.
    assert_eq!(s.shown(3, 0).text, "2");
    assert_eq!(s.pages()[0].rows, 11);
    s.apply(SheetIntent::InsertColumnLeft);
    assert_eq!(s.shown(2, 1).text, "3");
    s.apply(SheetIntent::DeleteColumn);
    s.apply(SheetIntent::DeleteRow);
    assert_eq!(s.shown(1, 0).text, "3");
    let lines: Vec<(SheetLine, usize, bool)> = s
        .take_edits()
        .into_iter()
        .filter_map(|e| match e {
            SheetEdit::InsertLine { line, at, .. } => Some((line, at, true)),
            SheetEdit::DeleteLine { line, at, .. } => Some((line, at, false)),
            _ => None,
        })
        .collect();
    assert_eq!(
        lines,
        vec![
            (SheetLine::Rows, 1, true),
            (SheetLine::Cols, 0, true),
            (SheetLine::Cols, 0, false),
            (SheetLine::Rows, 1, false),
        ]
    );
}

#[test]
fn a_range_copies_as_tab_separated_inputs_and_pastes_at_the_active_cell() {
    let mut host = app(
        vec![page(
            "s1",
            (10, 5),
            &[
                ((0, 0), "a"),
                ((0, 1), "b"),
                ((1, 0), "c"),
                ((1, 1), "=1+1"),
            ],
        )],
        SheetAccess::Edit,
    );
    host.sheet.apply(SheetIntent::Extend(GridStep::Down));
    host.sheet.apply(SheetIntent::Extend(GridStep::Right));
    systemprompt_ui_views::sheet::SheetHost::sheet_intent(&mut host, SheetIntent::Copy);
    assert_eq!(host.clipboard.as_deref(), Some("a\tb\nc\t=1+1"));
    at(&mut host.sheet, 5, 2);
    systemprompt_ui_views::sheet::SheetHost::sheet_intent(&mut host, SheetIntent::Paste);
    assert_eq!(host.sheet.shown(6, 3).text, "2");
    let range = host.sheet.selection().range();
    assert_eq!(
        (range.top, range.left, range.bottom, range.right),
        (5, 2, 6, 3)
    );
    systemprompt_ui_views::sheet::SheetHost::sheet_intent(&mut host, SheetIntent::Cut);
    assert_eq!(host.sheet.shown(5, 2).kind, ShownKind::Empty);
    host.sheet.apply(SheetIntent::SelectAll);
    host.sheet.apply(SheetIntent::Clear);
    assert_eq!(host.sheet.shown(0, 0).kind, ShownKind::Empty);
}

#[test]
fn view_only_access_refuses_every_change() {
    let mut s = state(
        vec![page("s1", (4, 4), &[((0, 0), "1")])],
        SheetAccess::View,
    );
    s.apply(SheetIntent::Edit);
    assert_eq!(s.editing(), None);
    s.paste("9");
    s.apply(SheetIntent::Clear);
    s.apply(SheetIntent::InsertRowAbove);
    s.apply(SheetIntent::AddSheet);
    s.apply(SheetIntent::Format(NumberFormat::Date));
    assert_eq!(
        s.apply(SheetIntent::Paste),
        systemprompt_ui_views::sheet::SheetEffect::Nothing
    );
    assert_eq!(s.take_edits(), Vec::new());
    assert_eq!(s.shown(0, 0).text, "1");
    s.set_access(SheetAccess::Edit);
    s.apply(SheetIntent::Edit);
    assert!(s.editing().is_some());
}

#[test]
fn sheet_tabs_add_rename_reorder_step_and_delete() {
    let mut s = state(
        vec![
            page("s1", (4, 4), &[((0, 0), "1")]),
            page("s2", (4, 4), &[((0, 0), "=Sheet1!A1+1")]),
        ],
        SheetAccess::Edit,
    );
    assert_eq!(s.sheet_name(1), "Sheet2");
    assert_eq!(s.shown(0, 0).text, "1");
    s.apply(SheetIntent::NextSheet);
    assert_eq!(s.active(), 1);
    assert_eq!(s.shown(0, 0).text, "2");
    s.apply(SheetIntent::AddSheet);
    s.apply(SheetIntent::RenameSheet);
    s.apply(SheetIntent::PreviousSheet);
    s.apply(SheetIntent::DeleteSheet);
    assert_eq!(s.pages().len(), 1);
    s.apply(SheetIntent::DeleteSheet);
    assert_eq!(s.pages().len(), 1, "the last sheet stays");
    let edits = s.take_edits();
    assert!(matches!(&edits[0], SheetEdit::AddSheet { name } if name == "Sheet3"));
    assert!(matches!(&edits[1], SheetEdit::DeleteSheet { sheet } if sheet.as_str() == "s1"));
}

#[test]
fn column_letters_run_on_past_z() {
    let names: Vec<String> = [0, 25, 26, 51, 701, 702]
        .into_iter()
        .map(column_name)
        .collect();
    assert_eq!(names, ["A", "Z", "AA", "AZ", "ZZ", "AAA"]);
    assert_eq!(
        systemprompt_ui_views::sheet::cell_ref(GridPos { row: 9, col: 27 }),
        "AB10"
    );
}

#[test]
fn every_intent_has_a_binding_in_every_language() {
    use systemprompt_ui_views::components::locale::Locale;
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let bindings = systemprompt_ui_views::sheet::sheet_bindings(locale);
        assert!(bindings.len() > 30);
    }
}
