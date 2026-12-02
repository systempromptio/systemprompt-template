//! Copy, cut and paste as tab-separated text, the format every spreadsheet
//! and text editor exchanges: rows by newline, cells by tab. A copy carries
//! the inputs, formulas included, so a paste back keeps them; a paste lands
//! at the active cell in one edit and selects what it wrote.

use super::intent::SheetEffect;
use super::model::SheetCellWrite;
use super::selection::GridPos;
use super::state::SheetState;

impl SheetState {
    #[must_use]
    pub fn copy_text(&self) -> String {
        let r = self.selection.range();
        (r.top..=r.bottom)
            .map(|row| {
                (r.left..=r.right)
                    .map(|col| self.input(row, col))
                    .collect::<Vec<_>>()
                    .join("\t")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub(crate) fn cut(&mut self) -> SheetEffect {
        let text = self.copy_text();
        if self.can_edit() {
            let writes = self
                .selection
                .range()
                .cells()
                .map(|(row, col)| SheetCellWrite {
                    row,
                    col,
                    value: String::new(),
                })
                .collect();
            self.write(writes);
            self.show_head();
        }
        SheetEffect::CopyText(text)
    }

    pub fn paste(&mut self, text: &str) {
        if !self.can_edit() || self.editing.is_some() {
            return;
        }
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let lines: Vec<Vec<&str>> = text
            .strip_suffix('\n')
            .unwrap_or(&text)
            .split('\n')
            .map(|line| line.split('\t').collect())
            .collect();
        let head = self.selection.head;
        let writes: Vec<SheetCellWrite> = lines
            .iter()
            .enumerate()
            .flat_map(|(r, cells)| {
                cells
                    .iter()
                    .enumerate()
                    .map(move |(c, value)| SheetCellWrite {
                        row: head.row + r,
                        col: head.col + c,
                        value: (*value).to_owned(),
                    })
            })
            .collect();
        let width = lines.iter().map(Vec::len).max().unwrap_or(1);
        self.write(writes);
        self.selection.anchor = head;
        self.selection.head = GridPos {
            row: head.row + lines.len().saturating_sub(1),
            col: head.col + width.saturating_sub(1),
        };
        self.show_head();
    }
}
