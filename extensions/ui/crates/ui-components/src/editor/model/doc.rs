//! The document an editor holds.
//!
//! Its blocks, the caret and the anchor, and the places in it a selection
//! covers.

use std::ops::Range;

use super::history::EditHistory;
use super::inline::Inline;
use super::kind::{BlockKey, BlockKind};
use super::ops::EditOp;
use crate::editor::runs::floor_char;

/// One block: its key, kind and cells (one for every kind but a table row).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditBlock {
    pub key: BlockKey,
    pub kind: BlockKind,
    pub cells: Vec<Inline>,
}

impl EditBlock {
    #[must_use]
    pub fn new(key: BlockKey, kind: BlockKind, cells: Vec<Inline>) -> Self {
        let cells = if cells.is_empty() || (kind.is_atom() && cells.len() > 1) {
            vec![Inline::default()]
        } else {
            cells
        };
        Self { key, kind, cells }
    }

    #[must_use]
    pub fn plain(&self) -> String {
        self.cells
            .iter()
            .map(|c| c.text.as_str())
            .collect::<Vec<_>>()
            .join("\t")
    }
}

/// A place in the document: a block index, a cell of it and a byte offset
/// on a character boundary of that cell's text. Ordered by block, cell,
/// then offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Hash)]
pub struct DocPos {
    pub block: usize,
    pub cell: usize,
    pub offset: usize,
}

// Why: a place held by block key, so it survives blocks added or removed
// above.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct KeyPos {
    pub(crate) key: BlockKey,
    pub(crate) cell: usize,
    pub(crate) offset: usize,
}

/// The whole document. `shape` moves when blocks are added or removed, so
/// a virtual list keeps its row keys between commits.
#[derive(Debug, Clone)]
pub struct EditDoc {
    pub(crate) blocks: Vec<EditBlock>,
    pub(crate) anchor: DocPos,
    pub(crate) caret: DocPos,
    pub(crate) shape: u64,
    minted: u64,
    pub(crate) history: EditHistory,
    pub(crate) outbox: Vec<EditOp>,
    unsent: Option<EditBlock>,
}

impl EditDoc {
    #[must_use]
    pub fn new(blocks: Vec<EditBlock>) -> Self {
        let mut doc = Self {
            blocks,
            anchor: DocPos::default(),
            caret: DocPos::default(),
            shape: 0,
            minted: 0,
            history: EditHistory::default(),
            outbox: Vec::new(),
            unsent: None,
        };
        doc.ensure_one();
        doc
    }

    // Why: a document always has a block to hold the caret. The paragraph
    // made for an empty source is announced to the source with the first
    // edit (`announce`), not before, so merely opening an empty document
    // writes nothing.
    pub(crate) fn ensure_one(&mut self) {
        if self.blocks.is_empty() {
            let key = self.mint();
            let block = EditBlock::new(key, BlockKind::Paragraph, Vec::new());
            self.blocks.push(block.clone());
            self.unsent = Some(block);
            self.shape += 1;
        }
    }

    // Why: the source must know the made-up paragraph before any edit that
    // names it, or it drops that edit as addressing an unknown block.
    pub(crate) fn announce(&mut self) {
        if let Some(block) = self.unsent.take()
            && self.index_of(block.key).is_some()
        {
            self.outbox.push(EditOp::InsertBlock { after: None, block });
        }
    }

    pub(crate) const fn mint(&mut self) -> BlockKey {
        self.minted += 1;
        BlockKey(BlockKey::MINTED | self.minted)
    }

    #[must_use]
    pub fn blocks(&self) -> &[EditBlock] {
        &self.blocks
    }

    #[must_use]
    pub const fn caret(&self) -> DocPos {
        self.caret
    }

    #[must_use]
    pub const fn anchor(&self) -> DocPos {
        self.anchor
    }

    pub(crate) fn index_of(&self, key: BlockKey) -> Option<usize> {
        self.blocks.iter().position(|b| b.key == key)
    }

    pub(crate) fn ordered(&self) -> (DocPos, DocPos) {
        (self.anchor.min(self.caret), self.anchor.max(self.caret))
    }

    #[must_use]
    pub fn has_selection(&self) -> bool {
        self.anchor != self.caret
    }

    // Why: a selection the caret's field cannot hold alone: it reaches
    // another block or another cell of a row.
    pub(crate) const fn spans_cells(&self) -> bool {
        self.anchor.block != self.caret.block || self.anchor.cell != self.caret.cell
    }

    pub(crate) fn cell(&self, pos: DocPos) -> &Inline {
        &self.blocks[pos.block].cells[pos.cell]
    }

    pub(crate) fn cell_len(&self, block: usize, cell: usize) -> usize {
        self.blocks[block].cells.get(cell).map_or(0, Inline::len)
    }

    // Why: the part of a cell the selection covers, for its highlight.
    #[must_use]
    pub fn selection_in(&self, block: usize, cell: usize) -> Option<Range<usize>> {
        let (a, b) = self.ordered();
        let here = (block, cell);
        if !self.has_selection() || here < (a.block, a.cell) || here > (b.block, b.cell) {
            return None;
        }
        let start = if here == (a.block, a.cell) {
            a.offset
        } else {
            0
        };
        let end = if here == (b.block, b.cell) {
            b.offset
        } else {
            self.cell_len(block, cell)
        };
        Some(start..end)
    }

    pub(crate) fn clamp(&self, pos: DocPos) -> DocPos {
        let block = pos.block.min(self.blocks.len() - 1);
        let cell = pos.cell.min(self.blocks[block].cells.len() - 1);
        let offset = floor_char(&self.blocks[block].cells[cell].text, pos.offset);
        DocPos {
            block,
            cell,
            offset,
        }
    }

    pub fn place(&mut self, pos: DocPos, extend: bool) {
        self.caret = self.clamp(pos);
        if !extend {
            self.anchor = self.caret;
        }
    }

    pub(crate) fn key_pos(&self, pos: DocPos) -> KeyPos {
        KeyPos {
            key: self.blocks[pos.block].key,
            cell: pos.cell,
            offset: pos.offset,
        }
    }

    pub(crate) fn resolve(&self, at: KeyPos) -> DocPos {
        let block = self.index_of(at.key).unwrap_or(self.caret.block);
        self.clamp(DocPos {
            block,
            cell: at.cell,
            offset: at.offset,
        })
    }

    // Why: the rows of the table a row block belongs to, in order.
    pub(crate) fn table_rows(&self, table: BlockKey) -> Vec<usize> {
        (0..self.blocks.len())
            .filter(
                |&i| matches!(self.blocks[i].kind, BlockKind::Row { table: t, .. } if t == table),
            )
            .collect()
    }

    // Why: the edits made since the last call, oldest first, for the
    // document source to apply; the editor never writes the shared copy.
    pub fn take_ops(&mut self) -> Vec<EditOp> {
        std::mem::take(&mut self.outbox)
    }
}
