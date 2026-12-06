//! The sheet's state answering intents: moving and extending the selection,
//! the draft's life from begin to commit, clearing and formatting a range,
//! inserting and deleting lines, resizing them and the sheet tabs.

use systemprompt_ui_components::theme::rune::TextEdit;

use super::format::NumberFormat;
use super::intent::{SheetEffect, SheetIntent};
use super::model::{SheetCellWrite, SheetEdit, SheetLine, shift_cells};
use super::selection::{GridPos, GridStep};
use super::state::SheetState;

impl SheetState {
    pub fn apply(&mut self, intent: SheetIntent) -> SheetEffect {
        match intent {
            SheetIntent::Move(step) => self.step(step, false),
            SheetIntent::Extend(step) => self.step(step, true),
            SheetIntent::Edit => self.begin(None),
            SheetIntent::Commit(step) => self.commit(Some(step)),
            SheetIntent::Cancel => self.cancel(),
            SheetIntent::Clear => self.clear(),
            SheetIntent::Copy => return SheetEffect::CopyText(self.copy_text()),
            SheetIntent::Cut => return self.cut(),
            SheetIntent::Paste => {
                return if self.can_edit() {
                    SheetEffect::ReadClipboard
                } else {
                    SheetEffect::Nothing
                };
            },
            SheetIntent::SelectAll => self.select_all(),
            SheetIntent::Format(format) => self.format(format),
            SheetIntent::CommentCells => {
                return self
                    .comment_range()
                    .map_or(SheetEffect::Nothing, SheetEffect::CommentCells);
            },
            other => self.apply_lines(other),
        }
        SheetEffect::Nothing
    }

    fn apply_lines(&mut self, intent: SheetIntent) {
        let head = self.selection.head;
        match intent {
            SheetIntent::InsertRowAbove => self.line(SheetLine::Rows, head.row, true),
            SheetIntent::InsertRowBelow => self.line(SheetLine::Rows, head.row + 1, true),
            SheetIntent::DeleteRow => self.line(SheetLine::Rows, head.row, false),
            SheetIntent::InsertColumnLeft => self.line(SheetLine::Cols, head.col, true),
            SheetIntent::InsertColumnRight => self.line(SheetLine::Cols, head.col + 1, true),
            SheetIntent::DeleteColumn => self.line(SheetLine::Cols, head.col, false),
            SheetIntent::Widen => self.grow(1, head.col, 1.0),
            SheetIntent::Narrow => self.grow(1, head.col, -1.0),
            SheetIntent::Taller => self.grow(0, head.row, 1.0),
            SheetIntent::Shorter => self.grow(0, head.row, -1.0),
            other => self.apply_tabs(&other),
        }
    }

    fn step(&mut self, step: GridStep, extend: bool) {
        if self.editing.is_some() {
            self.commit(None);
        }
        let bounds = self.extent();
        self.selection.step(step, extend, bounds);
        self.reveal(self.selection.head);
        self.show_head();
    }

    pub(crate) fn select(&mut self, pos: GridPos, extend: bool) {
        if self.editing.is_some() {
            self.commit(None);
        }
        let bounds = self.extent();
        self.selection.set(pos, extend);
        self.selection.clamp(bounds);
        self.show_head();
    }

    // Why: all is the data, not the empty cells drawn past it.
    fn select_all(&mut self) {
        let (rows, cols) = self
            .page()
            .map_or((1, 1), |p| (p.rows.max(1), p.cols.max(1)));
        self.selection.anchor = GridPos { row: 0, col: 0 };
        self.selection.head = GridPos {
            row: rows.saturating_sub(1),
            col: cols.saturating_sub(1),
        };
        self.show_head();
    }

    // Why: a draft opens on the active cell with its input, or with the
    // character that started it, which replaces the input.
    pub(crate) fn begin(&mut self, typed: Option<&str>) {
        if !self.can_edit() {
            return;
        }
        let head = self.selection.head;
        let text = typed.map_or_else(|| self.input(head.row, head.col).to_owned(), str::to_owned);
        self.editing = Some(head);
        self.cell_field = TextEdit::new(text.clone());
        self.cell_field.set_caret(text.len());
        self.bar_field = TextEdit::new(text);
    }

    pub(crate) fn mirror_from_cell(&mut self) {
        self.bar_field.text.clone_from(&self.cell_field.text);
    }

    pub(crate) fn mirror_from_bar(&mut self) {
        if self.editing.is_none() {
            if !self.can_edit() {
                self.show_head();
                return;
            }
            self.editing = Some(self.selection.head);
        }
        self.cell_field.text.clone_from(&self.bar_field.text);
    }

    pub(crate) fn commit(&mut self, then: Option<GridStep>) {
        let Some(at) = self.editing.take() else {
            if let Some(step) = then {
                self.step(step, false);
            }
            return;
        };
        let value = self.bar_field.text.clone();
        if value != self.input(at.row, at.col) {
            self.write(vec![SheetCellWrite {
                row: at.row,
                col: at.col,
                value,
            }]);
        }
        self.selection.set(at, false);
        match then {
            Some(step) => self.step(step, false),
            None => self.show_head(),
        }
    }

    fn cancel(&mut self) {
        self.editing = None;
        self.show_head();
    }

    // Why: only the cells that hold something are written, so clearing or
    // cutting a whole sheet queues no edit for its empty cells.
    pub(crate) fn clear(&mut self) {
        let writes: Vec<SheetCellWrite> = self
            .selection
            .range()
            .cells()
            .filter(|(r, c)| !self.input(*r, *c).is_empty())
            .map(|(row, col)| SheetCellWrite {
                row,
                col,
                value: String::new(),
            })
            .collect();
        self.write(writes);
        self.show_head();
    }

    // Why: the one way a cell changes here: laid over the workbook at once
    // and queued for the document in one edit.
    pub(crate) fn write(&mut self, writes: Vec<SheetCellWrite>) {
        if writes.is_empty() || !self.can_edit() {
            return;
        }
        let active = self.active;
        let page = &mut self.pages[active];
        for w in &writes {
            page.rows = page.rows.max(w.row + 1);
            page.cols = page.cols.max(w.col + 1);
            let cell = page.cells.entry((w.row, w.col)).or_default();
            cell.input.clone_from(&w.value);
            if cell.input.is_empty() && cell.style.is_none() && cell.fmt.is_none() {
                page.cells.remove(&(w.row, w.col));
            }
        }
        let (rows, cols) = (page.rows, page.cols);
        self.tracks[active][0].set_count(rows.max(super::state::SHOWN_ROWS));
        self.tracks[active][1].set_count(cols.max(super::state::SHOWN_COLS));
        self.edits.push(SheetEdit::WriteCells {
            sheet: page.id.clone(),
            writes,
        });
        self.resync();
    }

    fn format(&mut self, format: NumberFormat) {
        if !self.can_edit() {
            return;
        }
        let cells: Vec<(usize, usize)> = self.selection.range().cells().collect();
        let active = self.active;
        let page = &mut self.pages[active];
        let code = (format != NumberFormat::General).then(|| format.code().to_owned());
        // Why: General is no format at all: it leaves no empty cell behind,
        // and an empty cell given it is not added.
        for key in &cells {
            let blank = page.cells.get_mut(key).map(|cell| {
                cell.fmt.clone_from(&code);
                cell.input.is_empty() && cell.style.is_none() && cell.fmt.is_none()
            });
            match blank {
                Some(true) => {
                    page.cells.remove(key);
                },
                None if code.is_some() => page.cells.entry(*key).or_default().fmt.clone_from(&code),
                Some(false) | None => {},
            }
        }
        self.edits.push(SheetEdit::SetFormat {
            sheet: page.id.clone(),
            cells,
            format,
        });
        self.format_menu = false;
        self.rev += 1;
    }

    fn line(&mut self, line: SheetLine, at: usize, insert: bool) {
        if !self.can_edit() {
            return;
        }
        let active = self.active;
        let page = &mut self.pages[active];
        shift_cells(page, line, at, insert);
        let axis = usize::from(line == SheetLine::Cols);
        self.tracks[active][axis].shift(at, insert);
        let sheet = page.id.clone();
        self.edits.push(if insert {
            SheetEdit::InsertLine { sheet, line, at }
        } else {
            SheetEdit::DeleteLine { sheet, line, at }
        });
        let extent = self.extent();
        self.selection.clamp(extent);
        self.resync();
        self.show_head();
    }

    // Why: a key resize steps by the least size a line may have; sizes
    // are this reader's, the document stores none.
    fn grow(&mut self, axis: usize, at: usize, by: f32) {
        let least = self.metrics.least;
        if let Some(track) = self.tracks.get_mut(self.active).map(|t| &mut t[axis]) {
            let size = by.mul_add(least, track.size(at));
            track.resize(at, size, least);
            self.rev += 1;
        }
    }

    pub(crate) fn resize(&mut self, axis: usize, at: usize, size: f32) {
        let least = self.metrics.least;
        if let Some(track) = self.tracks.get_mut(self.active).map(|t| &mut t[axis]) {
            track.resize(at, size, least);
            self.rev += 1;
        }
    }
}
