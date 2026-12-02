//! The edits a keyboard makes on the document.
//!
//! Each is one undoable step of operations: typing, cutting a selection,
//! Return, Backspace and Delete.

use super::doc::{DocPos, EditBlock, EditDoc, KeyPos};
use super::history::TypedRun;
use super::inline::Inline;
use super::kind::BlockKind;
use super::ops::EditOp;

impl EditDoc {
    pub(super) fn kind_at(&self, block: usize) -> &BlockKind {
        &self.blocks[block].kind
    }

    fn clear(&mut self, block: usize, cell: usize, range: std::ops::Range<usize>) {
        if range.start >= range.end {
            return;
        }
        let key = self.blocks[block].key;
        let removed = self.blocks[block].cells[cell].slice(range.clone());
        self.run(EditOp::DeleteText {
            block: key,
            cell,
            range,
            removed,
        });
    }

    // Why: inside a step: removes what the selection covers. Rows are
    // emptied, never merged; a run of whole blocks between the ends goes.
    pub(crate) fn cut_selection(&mut self) -> bool {
        if !self.has_selection() {
            return false;
        }
        let (a, b) = self.ordered();
        let start = self.key_pos(a);
        if a.block == b.block {
            for cell in a.cell..=b.cell {
                let from = if cell == a.cell { a.offset } else { 0 };
                let to = if cell == b.cell {
                    b.offset
                } else {
                    self.cell_len(a.block, cell)
                };
                self.clear(a.block, cell, from..to);
            }
        } else {
            let end_key = self.blocks[b.block].key;
            let middle: Vec<EditBlock> = self.blocks[a.block + 1..b.block].to_vec();
            for cell in a.cell..self.blocks[a.block].cells.len() {
                let from = if cell == a.cell { a.offset } else { 0 };
                self.clear(a.block, cell, from..self.cell_len(a.block, cell));
            }
            for block in middle.into_iter().rev() {
                self.run(EditOp::DeleteBlock { after: None, block });
            }
            let end = self.index_of(end_key).unwrap_or(a.block);
            for cell in 0..=b.cell {
                let to = if cell == b.cell {
                    b.offset
                } else {
                    self.cell_len(end, cell)
                };
                self.clear(end, cell, 0..to);
            }
            let joins = |k: &BlockKind| !k.is_row() && !k.is_atom();
            if joins(&self.blocks[end].kind) && joins(self.kind_at(self.resolve(start).block)) {
                self.run(EditOp::JoinBlocks {
                    block: start.key,
                    next: end_key,
                });
            }
        }
        let at = self.resolve(start);
        self.place(at, false);
        true
    }

    // Why: inside a step: puts text at the caret; on an atom it opens a
    // paragraph after it first.
    pub(crate) fn put(&mut self, text: Inline) {
        if self.kind_at(self.caret.block).is_atom() {
            let at = self.caret.block;
            self.open_after(at, BlockKind::Paragraph);
        }
        let pos = self.caret;
        let len = text.len();
        self.run(EditOp::InsertText {
            block: self.blocks[pos.block].key,
            cell: pos.cell,
            at: pos.offset,
            text,
        });
        self.place(
            DocPos {
                offset: pos.offset + len,
                ..pos
            },
            false,
        );
    }

    pub(crate) fn open_after(&mut self, block: usize, kind: BlockKind) {
        let key = self.mint();
        let after = Some(self.blocks[block].key);
        self.run(EditOp::InsertBlock {
            after,
            block: EditBlock::new(key, kind, Vec::new()),
        });
        let at = self.resolve(KeyPos {
            key,
            cell: 0,
            offset: 0,
        });
        self.place(at, false);
    }

    // Why: typed characters, one step per word typed in one place; a
    // selection is replaced first.
    pub fn type_text(&mut self, s: &str) {
        let pos = self.caret;
        let typing =
            (!self.has_selection() && !self.kind_at(pos.block).is_atom()).then(|| TypedRun {
                block: self.blocks[pos.block].key,
                cell: pos.cell,
                start: pos.offset,
                end: pos.offset + s.len(),
                spaced: s.ends_with(char::is_whitespace),
            });
        if typing.is_none() {
            self.seal();
        }
        self.step(typing, |d| {
            d.cut_selection();
            d.put(Inline::plain(s));
        });
        self.apply_rules();
    }

    pub fn delete_selection(&mut self) -> bool {
        if !self.has_selection() {
            return false;
        }
        self.seal();
        self.step(None, |d| {
            d.cut_selection();
        });
        true
    }

    pub fn enter(&mut self) {
        self.seal();
        self.step(None, |d| {
            d.cut_selection();
            let pos = d.caret;
            let kind = d.kind_at(pos.block).clone();
            let empty = d.cell(pos).is_empty();
            match kind {
                BlockKind::Code { .. } => d.put(Inline::plain("\n")),
                BlockKind::Row { .. } => d.row_below(pos),
                k if k.is_atom() => d.open_after(pos.block, BlockKind::Paragraph),
                k if empty && (k.is_list() || k == BlockKind::Quote) => {
                    let key = d.blocks[pos.block].key;
                    d.run(EditOp::SetKind {
                        block: key,
                        kind: BlockKind::Paragraph,
                    });
                },
                k if pos.offset == 0 && !empty => d.open_before(pos.block, k.next()),
                k => d.split_at(pos, k.next()),
            }
        });
    }

    fn open_before(&mut self, block: usize, kind: BlockKind) {
        let key = self.mint();
        let after = block.checked_sub(1).map(|p| self.blocks[p].key);
        let keep = self.key_pos(self.caret);
        self.run(EditOp::InsertBlock {
            after,
            block: EditBlock::new(key, kind, Vec::new()),
        });
        let at = self.resolve(keep);
        self.place(at, false);
    }

    fn split_at(&mut self, pos: DocPos, kind: BlockKind) {
        let new = self.mint();
        self.run(EditOp::SplitBlock {
            block: self.blocks[pos.block].key,
            at: pos.offset,
            new,
            kind,
        });
        let at = self.resolve(KeyPos {
            key: new,
            cell: 0,
            offset: 0,
        });
        self.place(at, false);
    }
}
