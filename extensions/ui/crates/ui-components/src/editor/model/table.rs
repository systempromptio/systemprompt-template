//! Table editing.
//!
//! A table is a run of row blocks sharing a table key; the caret stands in
//! one cell, Tab and Shift+Tab walk the cells (Tab past the last adds a row),
//! and rows and columns are added and removed.

use super::doc::{DocPos, EditBlock, EditDoc, KeyPos};
use super::inline::Inline;
use super::kind::{BlockKey, BlockKind};
use super::ops::EditOp;

impl EditDoc {
    fn table_of(&self, block: usize) -> Option<BlockKey> {
        match self.blocks.get(block)?.kind {
            BlockKind::Row { table, .. } => Some(table),
            _ => None,
        }
    }

    // Why: where a block inserted at the caret goes: after the caret's
    // block, or after the whole table when the caret is in a row, so no
    // foreign block lands between two rows of one table.
    pub(crate) fn insert_point(&self) -> BlockKey {
        let block = self.caret.block;
        self.table_of(block)
            .and_then(|table| self.table_rows(table).last().copied())
            .map_or(self.blocks[block].key, |last| self.blocks[last].key)
    }

    fn new_row(&mut self, table: BlockKey, cells: usize) -> EditBlock {
        let key = self.mint();
        EditBlock::new(
            key,
            BlockKind::Row {
                table,
                header: false,
            },
            vec![Inline::default(); cells.max(1)],
        )
    }

    // Why: inside a step: Return in a cell goes to the same cell of the row
    // below, adding one under the last row.
    pub(crate) fn row_below(&mut self, pos: DocPos) {
        let Some(table) = self.table_of(pos.block) else {
            return;
        };
        let rows = self.table_rows(table);
        let next = rows.iter().copied().find(|&r| r > pos.block);
        let target = if let Some(next) = next {
            self.blocks[next].key
        } else {
            let row = self.new_row(table, self.blocks[pos.block].cells.len());
            let key = row.key;
            self.run(EditOp::InsertBlock {
                after: Some(self.blocks[pos.block].key),
                block: row,
            });
            key
        };
        let at = self.resolve(KeyPos {
            key: target,
            cell: pos.cell,
            offset: 0,
        });
        self.place(at, false);
    }

    // Why: Tab and Shift+Tab: the next or previous cell, the whole of its
    // text selected as a spreadsheet does; Tab past the last cell adds a row.
    pub fn tab(&mut self, back: bool) -> bool {
        let pos = self.caret;
        let Some(table) = self.table_of(pos.block) else {
            return self.indent(if back { -1 } else { 1 });
        };
        let cells = self.blocks[pos.block].cells.len();
        let target = if back {
            if pos.cell > 0 {
                Some((pos.block, pos.cell - 1))
            } else {
                self.table_rows(table)
                    .into_iter()
                    .rfind(|&r| r < pos.block)
                    .map(|r| (r, self.blocks[r].cells.len() - 1))
            }
        } else if pos.cell + 1 < cells {
            Some((pos.block, pos.cell + 1))
        } else {
            self.table_rows(table)
                .into_iter()
                .find(|&r| r > pos.block)
                .map(|r| (r, 0))
        };
        match target {
            Some((block, cell)) => {
                let end = self.cell_len(block, cell);
                self.place(
                    DocPos {
                        block,
                        cell,
                        offset: 0,
                    },
                    false,
                );
                self.place(
                    DocPos {
                        block,
                        cell,
                        offset: end,
                    },
                    true,
                );
            },
            None if !back => {
                self.seal();
                self.step(None, |d| d.row_below(DocPos { cell: 0, ..pos }));
            },
            None => {},
        }
        true
    }

    pub fn insert_table(&mut self, rows: usize, cols: usize) {
        self.seal();
        self.step(None, |d| {
            d.cut_selection();
            let table = d.mint();
            let mut after = d.insert_point();
            let mut first = None;
            for r in 0..rows.max(1) {
                let mut row = d.new_row(table, cols);
                row.kind = BlockKind::Row {
                    table,
                    header: r == 0,
                };
                let key = row.key;
                first.get_or_insert(key);
                d.run(EditOp::InsertBlock {
                    after: Some(after),
                    block: row,
                });
                after = key;
            }
            if let Some(key) = first {
                let at = d.resolve(KeyPos {
                    key,
                    cell: 0,
                    offset: 0,
                });
                d.place(at, false);
            }
        });
    }

    pub fn insert_row(&mut self, below: bool) -> bool {
        let pos = self.caret;
        let Some(table) = self.table_of(pos.block) else {
            return false;
        };
        self.seal();
        self.step(None, |d| {
            let row = d.new_row(table, d.blocks[pos.block].cells.len());
            let key = row.key;
            let after = if below {
                Some(d.blocks[pos.block].key)
            } else {
                pos.block.checked_sub(1).map(|p| d.blocks[p].key)
            };
            d.run(EditOp::InsertBlock { after, block: row });
            let at = d.resolve(KeyPos {
                key,
                cell: pos.cell,
                offset: 0,
            });
            d.place(at, false);
        });
        true
    }

    pub fn delete_row(&mut self) -> bool {
        let pos = self.caret;
        if self.table_of(pos.block).is_none() {
            return false;
        }
        self.seal();
        self.step(None, |d| {
            let block = d.blocks[pos.block].clone();
            d.run(EditOp::DeleteBlock { after: None, block });
            let at = pos.block.min(d.blocks.len() - 1);
            d.place(
                DocPos {
                    block: at,
                    cell: pos.cell,
                    offset: 0,
                },
                false,
            );
        });
        true
    }

    pub fn insert_column(&mut self, after: bool) -> bool {
        let pos = self.caret;
        let Some(table) = self.table_of(pos.block) else {
            return false;
        };
        let at = pos.cell + usize::from(after);
        self.seal();
        self.step(None, |d| {
            d.run(EditOp::InsertColumn { table, at });
            d.place(
                DocPos {
                    cell: at,
                    offset: 0,
                    ..pos
                },
                false,
            );
        });
        true
    }

    pub fn delete_column(&mut self) -> bool {
        let pos = self.caret;
        let Some(table) = self.table_of(pos.block) else {
            return false;
        };
        if self.blocks[pos.block].cells.len() < 2 {
            return false;
        }
        self.seal();
        self.step(None, |d| {
            d.run(EditOp::DeleteColumn {
                table,
                at: pos.cell,
            });
            d.place(
                DocPos {
                    cell: pos.cell.saturating_sub(1),
                    offset: 0,
                    ..pos
                },
                false,
            );
        });
        true
    }
}
