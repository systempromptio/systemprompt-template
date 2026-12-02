//! Backspace and Delete at a caret.
//!
//! Inside text they take a character; at a block's start Backspace outdents
//! or unwraps a list, joins the block to the one before or takes an atom,
//! and Delete at a block's end joins the next block or takes an atom.

use super::doc::{DocPos, EditDoc};
use super::kind::BlockKind;
use super::ops::EditOp;
use crate::editor::runs::{next_char, prev_char};

impl EditDoc {
    pub fn backspace(&mut self) {
        if self.delete_selection() {
            return;
        }
        let pos = self.caret;
        if pos.offset > 0 {
            let from = prev_char(&self.cell(pos).text, pos.offset);
            self.anchor = DocPos {
                offset: from,
                ..pos
            };
            self.delete_selection();
            return;
        }
        if pos.cell > 0 {
            let cell = pos.cell - 1;
            let offset = self.cell_len(pos.block, cell);
            self.place(
                DocPos {
                    cell,
                    offset,
                    ..pos
                },
                false,
            );
            return;
        }
        self.seal();
        self.step(None, |d| d.backspace_at_start(pos));
    }

    fn backspace_at_start(&mut self, pos: DocPos) {
        let kind = self.kind_at(pos.block).clone();
        let key = self.blocks[pos.block].key;
        if kind.is_atom() {
            let block = self.blocks[pos.block].clone();
            self.run(EditOp::DeleteBlock { after: None, block });
            let back = pos.block.saturating_sub(1);
            let end = self.end_of(back);
            self.place(end, false);
            return;
        }
        if !matches!(kind, BlockKind::Paragraph | BlockKind::Row { .. }) {
            let kind = match kind.level() {
                Some(level) if level > 1 => kind.with_level(level - 1),
                _ => BlockKind::Paragraph,
            };
            self.run(EditOp::SetKind { block: key, kind });
            return;
        }
        let Some(prev) = pos.block.checked_sub(1) else {
            return;
        };
        let prev_kind = self.kind_at(prev).clone();
        if prev_kind.is_atom() {
            let block = self.blocks[prev].clone();
            self.run(EditOp::DeleteBlock { after: None, block });
        } else if prev_kind.is_row() || kind.is_row() {
            let end = self.end_of(prev);
            self.place(end, false);
        } else {
            let end = self.end_of(prev);
            self.run(EditOp::JoinBlocks {
                block: self.blocks[prev].key,
                next: key,
            });
            self.place(end, false);
        }
    }

    pub(crate) fn end_of(&self, block: usize) -> DocPos {
        let cell = self.blocks[block].cells.len() - 1;
        DocPos {
            block,
            cell,
            offset: self.cell_len(block, cell),
        }
    }

    pub fn delete_forward(&mut self) {
        if self.delete_selection() {
            return;
        }
        let pos = self.caret;
        let len = self.cell_len(pos.block, pos.cell);
        if pos.offset < len && !self.kind_at(pos.block).is_atom() {
            let to = next_char(&self.cell(pos).text, pos.offset);
            self.anchor = DocPos { offset: to, ..pos };
            self.delete_selection();
            return;
        }
        let next = pos.block + 1;
        if next >= self.blocks.len() || self.kind_at(pos.block).is_row() {
            return;
        }
        self.seal();
        self.step(None, |d| {
            let next_kind = d.kind_at(next).clone();
            if next_kind.is_atom() {
                let block = d.blocks[next].clone();
                d.run(EditOp::DeleteBlock { after: None, block });
            } else if !next_kind.is_row() && !d.kind_at(pos.block).is_atom() {
                d.run(EditOp::JoinBlocks {
                    block: d.blocks[pos.block].key,
                    next: d.blocks[next].key,
                });
                d.place(pos, false);
            }
        });
    }
}
