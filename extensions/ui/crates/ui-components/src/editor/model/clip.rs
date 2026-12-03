//! The clipboard's forms of a selection.
//!
//! A structured fragment (blocks with their kinds and marks, pasted back
//! whole) and its plain text (cells by tabs, blocks by line breaks); and
//! plain text pasted from elsewhere, one block a line, each line's markdown
//! start read as a block kind.

use std::collections::HashMap;

use super::doc::{EditBlock, EditDoc, KeyPos};
use super::inline::Inline;
use super::kind::{BlockKey, BlockKind};
use super::ops::EditOp;
use super::rules::block_rule;

/// A copied piece of the document and its plain text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipFragment {
    pub blocks: Vec<EditBlock>,
    pub plain: String,
}

fn plain_of(blocks: &[EditBlock]) -> String {
    blocks
        .iter()
        .map(|b| match b.kind {
            BlockKind::Divider => "---".to_owned(),
            _ => b.plain(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

const fn text_block(b: &EditBlock) -> bool {
    !b.kind.is_row() && !b.kind.is_atom()
}

impl EditDoc {
    #[must_use]
    pub fn fragment(&self) -> Option<ClipFragment> {
        if !self.has_selection() {
            return None;
        }
        let (a, b) = self.ordered();
        let blocks: Vec<EditBlock> = (a.block..=b.block)
            .map(|i| {
                let src = &self.blocks[i];
                let cells = (0..src.cells.len())
                    .map(|c| {
                        self.selection_in(i, c)
                            .map_or_else(Inline::default, |r| src.cells[c].slice(r))
                    })
                    .collect();
                EditBlock::new(src.key, src.kind.clone(), cells)
            })
            .collect();
        let plain = plain_of(&blocks);
        Some(ClipFragment { blocks, plain })
    }

    // Why: pasted blocks are new blocks: fresh keys, and the rows of one
    // copied table share one fresh table key.
    fn fresh(&mut self, blocks: &[EditBlock]) -> Vec<EditBlock> {
        let mut tables: HashMap<BlockKey, BlockKey> = HashMap::new();
        blocks
            .iter()
            .map(|b| {
                let mut b = b.clone();
                b.key = self.mint();
                if let BlockKind::Row { table, header } = b.kind {
                    let table = *tables.entry(table).or_insert_with(|| self.mint());
                    b.kind = BlockKind::Row { table, header };
                }
                b
            })
            .collect()
    }

    pub fn paste_fragment(&mut self, fragment: &ClipFragment) {
        self.seal();
        self.step(None, |d| {
            d.cut_selection();
            let mut blocks = d.fresh(&fragment.blocks);
            let here = &d.blocks[d.caret.block];
            let here_text = text_block(here);
            if blocks.len() == 1 && text_block(&blocks[0]) && !here.kind.is_atom() {
                d.put(blocks.remove(0).cells.remove(0));
                return;
            }
            let tail = if here_text {
                if blocks.first().is_some_and(text_block) {
                    d.put(blocks.remove(0).cells.remove(0));
                }
                let new = d.mint();
                let kind = d.blocks[d.caret.block].kind.clone();
                d.run(EditOp::SplitBlock {
                    block: d.blocks[d.caret.block].key,
                    at: d.caret.offset,
                    new,
                    kind,
                });
                Some(new)
            } else {
                None
            };
            let last = if tail.is_some() && blocks.last().is_some_and(text_block) {
                blocks.pop()
            } else {
                None
            };
            let mut after = d.insert_point();
            for block in blocks {
                let key = block.key;
                d.run(EditOp::InsertBlock {
                    after: Some(after),
                    block,
                });
                after = key;
            }
            d.land(tail, last, after);
        });
    }

    fn land(&mut self, tail: Option<BlockKey>, last: Option<EditBlock>, after: BlockKey) {
        if let (Some(key), Some(last)) = (tail, last) {
            let text = last.cells.into_iter().next().unwrap_or_default();
            let offset = text.len();
            self.run(EditOp::InsertText {
                block: key,
                cell: 0,
                at: 0,
                text,
            });
            let at = self.resolve(KeyPos {
                key,
                cell: 0,
                offset,
            });
            self.place(at, false);
        } else {
            let block = self.index_of(after).unwrap_or(self.caret.block);
            let end = self.end_of(block);
            self.place(end, false);
        }
    }

    // Why: text from another app: one line stays in the block; more become
    // blocks, each line's markdown start (`# `, `- `, `1. `, `---`) its kind.
    // A code block holds line breaks, so there every line stays in it.
    pub fn paste_plain(&mut self, text: &str) {
        let text = text.replace("\r\n", "\n");
        let in_code = !self.spans_cells()
            && matches!(self.kind_at(self.ordered().0.block), BlockKind::Code { .. });
        if !text.contains('\n') || in_code {
            self.seal();
            self.step(None, |d| {
                d.cut_selection();
                d.put(Inline::plain(text));
            });
            return;
        }
        let blocks = text
            .split('\n')
            .map(|line| {
                let (kind, words) = line_kind(line);
                EditBlock::new(BlockKey(0), kind, vec![Inline::plain(words)])
            })
            .collect::<Vec<_>>();
        let plain = plain_of(&blocks);
        self.paste_fragment(&ClipFragment { blocks, plain });
    }

    #[must_use]
    pub fn selected_text(&self) -> String {
        self.fragment().map(|f| f.plain).unwrap_or_default()
    }
}

fn line_kind(line: &str) -> (BlockKind, &str) {
    if line == "---" {
        return (BlockKind::Divider, "");
    }
    let cut = line.find(' ').map_or(0, |i| i + 1);
    match block_rule(&line[..cut]) {
        Some(kind) if !kind.is_atom() => (kind, &line[cut..]),
        _ => (BlockKind::Paragraph, line),
    }
}
