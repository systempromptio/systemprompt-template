//! The editor kit's document source over a knowledge document's Markdown.
//!
//! Holds the body as blocks, hands them to the editor, applies the editor's
//! edit stream to its own copy and writes the copy back as Markdown, so
//! the host saves exactly what the reader sees.

use std::ops::Range;

use systemprompt_ui_components::editor::{
    BlockKey, BlockKind, DocumentSource, EditBlock, EditOp, Inline,
};

use super::markdown::{read_markdown, write_markdown};

/// A knowledge document's body as the editor's blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkdownSource {
    blocks: Vec<EditBlock>,
    saved: String,
}

fn clamp(range: &Range<usize>, inline: &Inline) -> Range<usize> {
    let end = range.end.min(inline.len());
    range.start.min(end)..end
}

impl MarkdownSource {
    #[must_use]
    pub fn new(markdown: &str) -> Self {
        let blocks = read_markdown(markdown);
        let saved = write_markdown(&blocks);
        Self { blocks, saved }
    }

    #[must_use]
    pub fn blocks(&self) -> &[EditBlock] {
        &self.blocks
    }

    #[must_use]
    pub fn markdown(&self) -> String {
        write_markdown(&self.blocks)
    }

    // Why: dirty against the Markdown last loaded or saved, compared as
    // written, so an edit undone by hand is clean again.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.markdown() != self.saved
    }

    pub fn mark_saved(&mut self) {
        self.saved = self.markdown();
    }

    fn index(&self, key: BlockKey) -> Option<usize> {
        self.blocks.iter().position(|b| b.key == key)
    }

    fn cell(&mut self, key: BlockKey, cell: usize) -> Option<&mut Inline> {
        let i = self.index(key)?;
        self.blocks[i].cells.get_mut(cell)
    }

    // Why: an operation naming a block this copy no longer has is skipped,
    // as the live source does for a block a collaborator removed.
    pub fn apply(&mut self, ops: &[EditOp]) {
        for op in ops {
            self.apply_one(op);
        }
    }

    fn apply_one(&mut self, op: &EditOp) -> Option<()> {
        match op {
            EditOp::InsertText {
                block,
                cell,
                at,
                text,
            } => {
                let inline = self.cell(*block, *cell)?;
                let at = (*at).min(inline.len());
                inline.insert(at, &text.text, &text.marks);
            },
            EditOp::DeleteText {
                block, cell, range, ..
            } => {
                let inline = self.cell(*block, *cell)?;
                let range = clamp(range, inline);
                inline.cut(range);
            },
            EditOp::AddMark {
                block,
                cell,
                range,
                mark,
            } => {
                let inline = self.cell(*block, *cell)?;
                let range = clamp(range, inline);
                inline.add_mark(range, mark.clone());
            },
            EditOp::RemoveMark {
                block,
                cell,
                range,
                kind,
            } => {
                let inline = self.cell(*block, *cell)?;
                let range = clamp(range, inline);
                inline.remove_mark(&range, *kind);
            },
            _ => return self.structure(op),
        }
        Some(())
    }

    fn structure(&mut self, op: &EditOp) -> Option<()> {
        match op {
            EditOp::InsertBlock { after, block } => {
                let at = match after {
                    Some(key) => self.index(*key)? + 1,
                    None => 0,
                };
                self.blocks.insert(at, block.clone());
            },
            EditOp::DeleteBlock { block, .. } => {
                let i = self.index(block.key)?;
                self.blocks.remove(i);
            },
            EditOp::SplitBlock {
                block,
                at,
                new,
                kind,
            } => {
                let i = self.index(*block)?;
                let head = self.blocks[i].cells.first_mut()?;
                let at = (*at).min(head.len());
                let tail = head.cut(at..head.len());
                self.blocks
                    .insert(i + 1, EditBlock::new(*new, kind.clone(), vec![tail]));
            },
            EditOp::JoinBlocks { block, next } => {
                let j = self.index(*next)?;
                self.index(*block)?;
                let gone = self.blocks.remove(j);
                let i = self.index(*block)?;
                let head = self.blocks[i].cells.first_mut()?;
                if let Some(tail) = gone.cells.first() {
                    head.append(tail);
                }
            },
            EditOp::SetKind { block, kind } => {
                let i = self.index(*block)?;
                self.blocks[i].kind = kind.clone();
            },
            EditOp::InsertColumn { table, at } => self.column(*table, *at, true),
            EditOp::DeleteColumn { table, at } => self.column(*table, *at, false),
            _ => return None,
        }
        Some(())
    }

    fn column(&mut self, table: BlockKey, at: usize, insert: bool) {
        for b in &mut self.blocks {
            if !matches!(b.kind, BlockKind::Row { table: t, .. } if t == table) {
                continue;
            }
            if insert {
                b.cells.insert(at.min(b.cells.len()), Inline::default());
            } else if at < b.cells.len() && b.cells.len() > 1 {
                b.cells.remove(at);
            }
        }
    }
}

impl DocumentSource for MarkdownSource {
    fn read_blocks(&self) -> Vec<EditBlock> {
        self.blocks.clone()
    }

    fn read_block(&self, key: BlockKey) -> Option<EditBlock> {
        self.blocks.iter().find(|b| b.key == key).cloned()
    }
}
