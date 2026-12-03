//! The typed edit stream.
//!
//! Every change the editor makes, as one operation a document source
//! applies to its own copy, and how each is undone.

use std::ops::Range;

use super::doc::{EditBlock, EditDoc};
use super::inline::{EditMark, Inline, MarkKind};
use super::kind::{BlockKey, BlockKind};
use crate::editor::runs::floor_char;

// Why: an operation's offsets were taken against an older copy of the text
// (undo after a collaborator's edit), so they are held to the text's length
// and its character boundaries rather than trusted.
fn bounded(text: &str, range: &Range<usize>) -> Range<usize> {
    floor_char(text, range.start)..floor_char(text, range.end)
}

/// One edit, addressed by block key, cell and byte offsets. Each carries
/// what an undo of it needs, so the stream is lossless.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditOp {
    InsertText {
        block: BlockKey,
        cell: usize,
        at: usize,
        text: Inline,
    },
    DeleteText {
        block: BlockKey,
        cell: usize,
        range: Range<usize>,
        removed: Inline,
    },
    AddMark {
        block: BlockKey,
        cell: usize,
        range: Range<usize>,
        mark: EditMark,
    },
    RemoveMark {
        block: BlockKey,
        cell: usize,
        range: Range<usize>,
        kind: MarkKind,
    },
    InsertBlock {
        after: Option<BlockKey>,
        block: EditBlock,
    },
    DeleteBlock {
        after: Option<BlockKey>,
        block: EditBlock,
    },
    SplitBlock {
        block: BlockKey,
        at: usize,
        new: BlockKey,
        kind: BlockKind,
    },
    JoinBlocks {
        block: BlockKey,
        next: BlockKey,
    },
    SetKind {
        block: BlockKey,
        kind: BlockKind,
    },
    InsertColumn {
        table: BlockKey,
        at: usize,
    },
    DeleteColumn {
        table: BlockKey,
        at: usize,
    },
}

fn restore(block: BlockKey, cell: usize, spans: Vec<super::inline::MarkSpan>) -> Vec<EditOp> {
    spans
        .into_iter()
        .map(|m| EditOp::AddMark {
            block,
            cell,
            range: m.range,
            mark: m.mark,
        })
        .collect()
}

impl EditDoc {
    // Why: applies one operation to the editor's copy and answers the
    // operations that undo it, or None when it names a block or cell that
    // is gone (a collaborator removed it), leaving the copy as it was.
    pub(crate) fn apply(&mut self, op: &EditOp) -> Option<Vec<EditOp>> {
        match op {
            EditOp::InsertText {
                block,
                cell,
                at,
                text,
            } => self.op_insert(*block, *cell, *at, text),
            EditOp::DeleteText {
                block, cell, range, ..
            } => self.op_delete(*block, *cell, range),
            EditOp::AddMark {
                block,
                cell,
                range,
                mark,
            } => {
                let i = self.index_of(*block)?;
                let inline = self.blocks[i].cells.get_mut(*cell)?;
                let range = bounded(&inline.text, range);
                let prior = inline.spans_of(mark.kind(), &range);
                inline.add_mark(range.clone(), mark.clone());
                let mut undo = vec![EditOp::RemoveMark {
                    block: *block,
                    cell: *cell,
                    range,
                    kind: mark.kind(),
                }];
                undo.extend(restore(*block, *cell, prior));
                Some(undo)
            },
            EditOp::RemoveMark {
                block,
                cell,
                range,
                kind,
            } => {
                let i = self.index_of(*block)?;
                let inline = self.blocks[i].cells.get_mut(*cell)?;
                let range = bounded(&inline.text, range);
                let prior = inline.spans_of(*kind, &range);
                inline.remove_mark(&range, *kind);
                Some(restore(*block, *cell, prior))
            },
            _ => self.apply_structure(op),
        }
    }

    fn op_insert(
        &mut self,
        key: BlockKey,
        cell: usize,
        at: usize,
        text: &Inline,
    ) -> Option<Vec<EditOp>> {
        let i = self.index_of(key)?;
        let inline = self.blocks[i].cells.get_mut(cell)?;
        let at = floor_char(&inline.text, at);
        inline.insert(at, &text.text, &text.marks);
        Some(vec![EditOp::DeleteText {
            block: key,
            cell,
            range: at..at + text.len(),
            removed: text.clone(),
        }])
    }

    fn op_delete(
        &mut self,
        key: BlockKey,
        cell: usize,
        range: &Range<usize>,
    ) -> Option<Vec<EditOp>> {
        let i = self.index_of(key)?;
        let inline = self.blocks[i].cells.get_mut(cell)?;
        let range = bounded(&inline.text, range);
        let removed = inline.cut(range.clone());
        Some(vec![EditOp::InsertText {
            block: key,
            cell,
            at: range.start,
            text: removed,
        }])
    }

    fn after_of(&self, i: usize) -> Option<BlockKey> {
        i.checked_sub(1).map(|p| self.blocks[p].key)
    }

    fn apply_structure(&mut self, op: &EditOp) -> Option<Vec<EditOp>> {
        match op {
            EditOp::InsertBlock { after, block } => {
                let at = match after {
                    Some(key) => self.index_of(*key)? + 1,
                    None => 0,
                };
                self.blocks.insert(at, block.clone());
                self.shape += 1;
                Some(vec![EditOp::DeleteBlock {
                    after: *after,
                    block: block.clone(),
                }])
            },
            EditOp::DeleteBlock { block, .. } => {
                let i = self.index_of(block.key)?;
                let after = self.after_of(i);
                let gone = self.blocks.remove(i);
                self.shape += 1;
                Some(vec![EditOp::InsertBlock { after, block: gone }])
            },
            EditOp::SplitBlock {
                block,
                at,
                new,
                kind,
            } => self.op_split(*block, *at, *new, kind),
            EditOp::JoinBlocks { block, next } => self.op_join(*block, *next),
            EditOp::SetKind { block, kind } => {
                let i = self.index_of(*block)?;
                let before = std::mem::replace(&mut self.blocks[i].kind, kind.clone());
                Some(vec![EditOp::SetKind {
                    block: *block,
                    kind: before,
                }])
            },
            EditOp::InsertColumn { table, at } => self.op_column(*table, *at, true),
            EditOp::DeleteColumn { table, at } => self.op_column(*table, *at, false),
            _ => None,
        }
    }

    fn op_split(
        &mut self,
        key: BlockKey,
        at: usize,
        new: BlockKey,
        kind: &BlockKind,
    ) -> Option<Vec<EditOp>> {
        let i = self.index_of(key)?;
        let head = self.blocks[i].cells.first_mut()?;
        let at = floor_char(&head.text, at);
        let tail = head.cut(at..head.len());
        self.blocks
            .insert(i + 1, EditBlock::new(new, kind.clone(), vec![tail]));
        self.shape += 1;
        Some(vec![EditOp::JoinBlocks {
            block: key,
            next: new,
        }])
    }

    fn op_join(&mut self, key: BlockKey, next: BlockKey) -> Option<Vec<EditOp>> {
        let i = self.index_of(key)?;
        let j = self.index_of(next)?;
        let gone = self.blocks.remove(j);
        let i = if j < i { i - 1 } else { i };
        let head = self.blocks[i].cells.first_mut()?;
        let at = head.len();
        if let Some(tail) = gone.cells.first() {
            head.append(tail);
        }
        self.shape += 1;
        Some(vec![EditOp::SplitBlock {
            block: key,
            at,
            new: next,
            kind: gone.kind,
        }])
    }

    fn op_column(&mut self, table: BlockKey, at: usize, insert: bool) -> Option<Vec<EditOp>> {
        let rows = self.table_rows(table);
        if rows.is_empty() {
            return None;
        }
        let mut undo = Vec::new();
        for i in rows {
            let key = self.blocks[i].key;
            let cells = &mut self.blocks[i].cells;
            if insert {
                cells.insert(at.min(cells.len()), Inline::default());
            } else if at < cells.len() && cells.len() > 1 {
                let gone = cells.remove(at);
                if !gone.is_empty() {
                    undo.push(EditOp::InsertText {
                        block: key,
                        cell: at,
                        at: 0,
                        text: gone,
                    });
                }
            }
        }
        let flip = if insert {
            EditOp::DeleteColumn { table, at }
        } else {
            EditOp::InsertColumn { table, at }
        };
        undo.insert(0, flip);
        Some(undo)
    }
}
