//! Keyboard input in the spreadsheet convention: arrows and Tab move (Shift
//! extends), Return or F2 edits, a printable key replaces the cell, Delete
//! clears the range, Escape drops a draft. While a cell is being edited only
//! the keys that end the edit are taken; the rest belong to the field.

use systemprompt_ui_components::theme::rune::{Key, KeyEvent, Tx};

use super::intent::{SheetHost, SheetIntent};
use super::selection::GridStep;

pub(crate) const GRID: &str = "sheet-grid";
pub(crate) const CELL_FIELD: &str = "sheet-cell-input";
pub(crate) const BAR_FIELD: &str = "sheet-bar-input";

const fn arrow(key: &Key) -> Option<GridStep> {
    match key {
        Key::Up => Some(GridStep::Up),
        Key::Down => Some(GridStep::Down),
        Key::Left => Some(GridStep::Left),
        Key::Right => Some(GridStep::Right),
        _ => None,
    }
}

const fn command(ev: &KeyEvent) -> Option<SheetIntent> {
    let Key::Command(c) = ev.key else {
        return None;
    };
    match c {
        'c' => Some(SheetIntent::Copy),
        'x' => Some(SheetIntent::Cut),
        'v' => Some(SheetIntent::Paste),
        'a' => Some(SheetIntent::SelectAll),
        _ => None,
    }
}

const fn selecting(ev: &KeyEvent) -> Option<SheetIntent> {
    let shift = ev.mods.shift;
    if let Some(step) = arrow(&ev.key) {
        return Some(if shift {
            SheetIntent::Extend(step)
        } else {
            SheetIntent::Move(step)
        });
    }
    match ev.key {
        Key::Tab if shift => Some(SheetIntent::Move(GridStep::Left)),
        Key::Tab => Some(SheetIntent::Move(GridStep::Right)),
        Key::Enter | Key::Function(2) => Some(SheetIntent::Edit),
        Key::Delete | Key::Backspace => Some(SheetIntent::Clear),
        Key::PageDown if ev.mods.ctrl => Some(SheetIntent::NextSheet),
        Key::PageUp if ev.mods.ctrl => Some(SheetIntent::PreviousSheet),
        _ => command(ev),
    }
}

// Why: the grid's own keys. A printable key starts a draft with that
// character, as a spreadsheet does, and the cell's field takes focus.
pub(crate) fn grid_key<S: SheetHost>(s: &mut S, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if let Key::Text(typed) = &ev.key
        && !ev.mods.cmd
        && !ev.mods.ctrl
        && !ev.mods.alt
    {
        let sheet = s.sheet();
        sheet.begin(Some(typed));
        if sheet.editing().is_some() {
            tx.focus(CELL_FIELD, false);
        }
        return true;
    }
    let Some(intent) = selecting(ev) else {
        return false;
    };
    let edit = intent == SheetIntent::Edit;
    s.sheet_intent(intent);
    if edit && s.sheet().editing().is_some() {
        tx.focus(CELL_FIELD, false);
    }
    true
}

// Why: the keys that end a draft, from the cell's field or the formula bar;
// focus goes back to the grid so the next key moves.
pub(crate) fn field_key<S: SheetHost>(s: &mut S, ev: &KeyEvent, tx: &mut Tx) -> bool {
    let shift = ev.mods.shift;
    let intent = match ev.key {
        Key::Enter if shift => SheetIntent::Commit(GridStep::Up),
        Key::Enter => SheetIntent::Commit(GridStep::Down),
        Key::Tab if shift => SheetIntent::Commit(GridStep::Left),
        Key::Tab => SheetIntent::Commit(GridStep::Right),
        Key::Escape => SheetIntent::Cancel,
        _ => return false,
    };
    s.sheet_intent(intent);
    tx.focus(GRID, false);
    true
}
