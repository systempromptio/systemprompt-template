// The spreadsheet in Rune's headless runtime: typing into the grid opens a
// draft in the cell's kit field and Return commits it, the formula bar
// edits the same draft, arrows move and extend, Mod+C and Mod+V copy and
// paste through the host, a wheel scrolls a 10,000 by 100 sheet with only
// the rows and columns in view built, view-only access shows its notice,
// and a tab press switches sheets.

use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::sheet::{GridPos, SheetAccess, SheetEdit, SheetIntent};

use crate::sheet_support::{DT, SheetApp, app, large, page, run, settle};

fn key(rt: &mut Runtime<SheetApp>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    rt.frame(DT);
}

fn plain(rt: &mut Runtime<SheetApp>, k: Key) {
    key(rt, k, Mods::default());
}

fn focus_grid(rt: &mut Runtime<SheetApp>) {
    rt.update(|_, tx| tx.focus("sheet-grid", false));
    settle(rt);
}

fn press(rt: &mut Runtime<SheetApp>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key} is drawn"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn small() -> Runtime<SheetApp> {
    let mut rt = run(app(
        vec![
            page("s1", (20, 8), &[((0, 0), "4"), ((1, 0), "=A1*2")]),
            page("s2", (5, 5), &[]),
        ],
        SheetAccess::Edit,
    ));
    focus_grid(&mut rt);
    rt
}

#[test]
fn typing_in_the_grid_opens_a_draft_and_return_commits_it_and_moves_down() {
    let mut rt = small();
    plain(&mut rt, Key::Text("9".into()));
    settle(&mut rt);
    assert_eq!(rt.state.sheet.editing(), Some(GridPos { row: 0, col: 0 }));
    assert!(
        rt.find("sheet-cell-input").is_some(),
        "the kit field sits on the cell"
    );
    plain(&mut rt, Key::Text("1".into()));
    assert_eq!(rt.state.sheet.draft(), "91", "the bar follows the cell");
    plain(&mut rt, Key::Enter);
    settle(&mut rt);
    assert_eq!(rt.state.sheet.editing(), None);
    assert_eq!(rt.state.sheet.selection().head, GridPos { row: 1, col: 0 });
    assert_eq!(rt.state.sheet.shown(1, 0).text, "182");
    let edits = rt.state.sheet.take_edits();
    assert!(matches!(&edits[..], [SheetEdit::WriteCells { .. }]));
}

#[test]
fn the_formula_bar_edits_the_same_draft() {
    let mut rt = small();
    rt.update(|_, tx| tx.focus("sheet-bar-input", false));
    settle(&mut rt);
    plain(&mut rt, Key::End);
    plain(&mut rt, Key::Text("0".into()));
    settle(&mut rt);
    assert_eq!(rt.state.sheet.editing(), Some(GridPos { row: 0, col: 0 }));
    plain(&mut rt, Key::Enter);
    settle(&mut rt);
    assert_eq!(rt.state.sheet.shown(0, 0).text, "40");
    assert_eq!(rt.state.sheet.shown(1, 0).text, "80");
}

#[test]
fn arrows_move_shift_extends_and_escape_drops_a_draft() {
    let mut rt = small();
    plain(&mut rt, Key::Down);
    plain(&mut rt, Key::Right);
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    key(&mut rt, Key::Down, shift);
    key(&mut rt, Key::Right, shift);
    let range = rt.state.sheet.selection().range();
    assert_eq!(
        (range.top, range.left, range.bottom, range.right),
        (1, 1, 2, 2)
    );
    plain(&mut rt, Key::Text("x".into()));
    settle(&mut rt);
    plain(&mut rt, Key::Escape);
    settle(&mut rt);
    assert_eq!(rt.state.sheet.editing(), None);
    assert_eq!(rt.state.sheet.take_edits(), Vec::new());
}

#[test]
fn copy_and_paste_go_through_the_host_clipboard() {
    let mut rt = small();
    let cmd = Mods {
        cmd: true,
        ..Mods::default()
    };
    key(&mut rt, Key::Command('c'), cmd);
    assert_eq!(rt.state.clipboard.as_deref(), Some("4"));
    plain(&mut rt, Key::Right);
    key(&mut rt, Key::Command('v'), cmd);
    assert_eq!(rt.state.sheet.shown(0, 1).text, "4");
}

#[test]
fn a_wheel_scrolls_a_large_sheet_with_only_the_window_built() {
    let mut rt = run(app(vec![large(10_000, 100, 4)], SheetAccess::Edit));
    let before = rt.elements().len();
    assert!(rt.find("sp0").is_some());
    for _ in 0..50 {
        rt.wheel_xy(640.0, 400.0, -120.0, -4000.0);
        rt.frame(DT);
    }
    settle(&mut rt);
    let [x, y] = rt.state.sheet.scroll();
    assert!(y > 100_000.0 && x > 1000.0, "scrolled to {x}, {y}");
    assert!(rt.find("sp0").is_none(), "rows out of view are not built");
    let after = rt.elements().len();
    assert!(
        after < before * 2,
        "the window stays the same size: {before} then {after}"
    );
    let built: Vec<usize> = rt
        .elements()
        .iter()
        .filter_map(|e| e.key.as_deref()?.strip_prefix("sp")?.parse().ok())
        .collect();
    assert!(
        !built.is_empty() && built.iter().all(|r| *r > 1000),
        "rows built: {built:?}"
    );
}

#[test]
fn view_only_access_draws_its_notice_and_opens_no_draft() {
    let mut rt = run(app(
        vec![page("s1", (5, 5), &[((0, 0), "1")])],
        SheetAccess::View,
    ));
    focus_grid(&mut rt);
    assert!(rt.find("sheet-read-only").is_some());
    assert!(rt.find("sheet-add").is_none());
    plain(&mut rt, Key::Text("2".into()));
    settle(&mut rt);
    assert_eq!(rt.state.sheet.editing(), None);
}

#[test]
fn the_rows_menu_opens_inserts_a_row_and_closes() {
    let mut rt = small();
    assert!(rt.find("sheet-row-below").is_none());
    press(&mut rt, "sheet-rows");
    assert!(rt.find("sheet-row-below").is_some());
    assert!(
        rt.find("sheet-column-right").is_none(),
        "one menu at a time"
    );
    press(&mut rt, "sheet-row-below");
    assert!(rt.find("sheet-row-below").is_none());
    let inserted = rt
        .state
        .sheet
        .take_edits()
        .into_iter()
        .any(|e| matches!(e, SheetEdit::InsertLine { at: 1, .. }));
    assert!(inserted, "the row went in below the active one");
}

#[test]
fn opening_the_columns_menu_closes_the_rows_menu() {
    let mut rt = small();
    press(&mut rt, "sheet-rows");
    press(&mut rt, "sheet-columns");
    // Why: an open menu takes the press outside it to close itself, so the
    // Columns trigger answers the press after that one.
    assert!(rt.find("sheet-row-above").is_none());
    press(&mut rt, "sheet-columns");
    assert!(rt.find("sheet-column-left").is_some());
    assert!(rt.find("sheet-row-above").is_none());
}

#[test]
fn view_only_access_leaves_the_structure_menus_shut() {
    let mut rt = run(app(
        vec![page("s1", (5, 5), &[((0, 0), "1")])],
        SheetAccess::View,
    ));
    press(&mut rt, "sheet-rows");
    press(&mut rt, "sheet-columns");
    assert!(rt.find("sheet-row-above").is_none());
    assert!(rt.find("sheet-column-left").is_none());
}

#[test]
fn a_tab_press_switches_the_sheet() {
    let mut rt = small();
    let (x, y) = rt.find("sheet-tab-1").expect("the second tab");
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    assert_eq!(rt.state.sheet.active(), 1);
    assert!(rt.find("sheet-add").is_some());
}

#[test]
fn a_rename_follows_its_sheet_and_ends_when_the_sheet_is_gone() {
    let mut rt = small();
    rt.update(|a, _| {
        a.sheet.apply(SheetIntent::NextSheet);
        a.sheet.apply(SheetIntent::RenameSheet);
    });
    settle(&mut rt);
    assert!(rt.find("sheet-rename-1").is_some());
    rt.update(|a, _| {
        let moved = a.sheet.receive(vec![
            page("s2", (5, 5), &[]),
            page("s1", (20, 8), &[((0, 0), "4")]),
        ]);
        assert!(moved.is_ok());
    });
    settle(&mut rt);
    assert!(
        rt.find("sheet-rename-0").is_some(),
        "the field moves with its sheet"
    );
    rt.update(|a, _| {
        let shrunk = a.sheet.receive(vec![page("s1", (20, 8), &[((0, 0), "4")])]);
        assert!(shrunk.is_ok());
    });
    settle(&mut rt);
    assert!(rt.find("sheet-rename-0").is_none());
    let renamed = rt
        .state
        .sheet
        .take_edits()
        .into_iter()
        .any(|e| matches!(e, SheetEdit::RenameSheet { .. }));
    assert!(!renamed, "a sheet that is gone is never renamed");
}
