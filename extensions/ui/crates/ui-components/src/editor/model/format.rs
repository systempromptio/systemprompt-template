//! Formatting over the selection.
//!
//! Marks toggled or cleared on every cell it covers, a link set, the kind of
//! every block it touches, list levels, todo ticks and atoms inserted at the
//! caret.

use std::ops::Range;

use super::doc::{EditBlock, EditDoc, KeyPos};
use super::inline::{EditMark, MarkKind};
use super::kind::{BlockKey, BlockKind};
use super::ops::EditOp;

impl EditDoc {
    // Why: every (block, cell, range) the selection covers, empty ones out.
    pub(crate) fn covered(&self) -> Vec<(usize, usize, Range<usize>)> {
        let (a, b) = self.ordered();
        let mut out = Vec::new();
        for block in a.block..=b.block {
            for cell in 0..self.blocks[block].cells.len() {
                if let Some(r) = self.selection_in(block, cell).filter(|r| r.start < r.end) {
                    out.push((block, cell, r));
                }
            }
        }
        out
    }

    #[must_use]
    pub fn mark_active(&self, kind: MarkKind) -> bool {
        let covered = self.covered();
        !covered.is_empty()
            && covered
                .iter()
                .all(|(b, c, r)| self.blocks[*b].cells[*c].covers(kind, r))
    }

    // Why: on when any covered part lacks it, else off, as the web
    // toolbar's toggle does; a caret with no selection is the field's own.
    pub fn toggle_mark(&mut self, mark: &EditMark) -> bool {
        let covered = self.covered();
        if covered.is_empty() {
            return false;
        }
        let on = !self.mark_active(mark.kind());
        self.seal();
        self.step(None, |d| {
            for (b, cell, range) in covered {
                let block = d.blocks[b].key;
                let op = if on {
                    EditOp::AddMark {
                        block,
                        cell,
                        range,
                        mark: mark.clone(),
                    }
                } else {
                    EditOp::RemoveMark {
                        block,
                        cell,
                        range,
                        kind: mark.kind(),
                    }
                };
                d.run(op);
            }
        });
        true
    }

    pub fn set_link(&mut self, href: Option<&str>) -> bool {
        let covered = self.covered();
        if covered.is_empty() {
            return false;
        }
        self.seal();
        self.step(None, |d| {
            for (b, cell, range) in covered {
                let block = d.blocks[b].key;
                let op = match href {
                    Some(h) => EditOp::AddMark {
                        block,
                        cell,
                        range,
                        mark: EditMark::Link(h.to_owned()),
                    },
                    None => EditOp::RemoveMark {
                        block,
                        cell,
                        range,
                        kind: MarkKind::Link,
                    },
                };
                d.run(op);
            }
        });
        true
    }

    pub fn clear_marks(&mut self) -> bool {
        let covered = self.covered();
        if covered.is_empty() {
            return false;
        }
        self.seal();
        self.step(None, |d| {
            for (b, cell, range) in covered {
                let block = d.blocks[b].key;
                let kinds: Vec<MarkKind> = d.blocks[b].cells[cell]
                    .marks
                    .iter()
                    .filter(|m| m.range.start < range.end && m.range.end > range.start)
                    .map(|m| m.mark.kind())
                    .collect();
                for kind in kinds {
                    d.run(EditOp::RemoveMark {
                        block,
                        cell,
                        range: range.clone(),
                        kind,
                    });
                }
            }
        });
        true
    }

    fn touched_text_blocks(&self) -> Vec<usize> {
        let (a, b) = self.ordered();
        (a.block..=b.block)
            .filter(|&i| !self.blocks[i].kind.is_row() && !self.blocks[i].kind.is_atom())
            .collect()
    }

    pub fn set_kind(&mut self, kind: &BlockKind) -> bool {
        let blocks = self.touched_text_blocks();
        if blocks.is_empty() || kind.is_row() || kind.is_atom() {
            return false;
        }
        self.seal();
        self.step(None, |d| {
            for i in blocks {
                let block = d.blocks[i].key;
                d.run(EditOp::SetKind {
                    block,
                    kind: kind.clone(),
                });
            }
        });
        true
    }

    // Why: Tab and Shift+Tab on list items move them a level in or out;
    // anything else is left alone and the key is not taken. An item already
    // at the edge keeps the key but makes no step, so Undo is not spent on
    // a change that changed nothing.
    pub fn indent(&mut self, delta: i8) -> bool {
        let lists: Vec<usize> = self
            .touched_text_blocks()
            .into_iter()
            .filter(|&i| self.blocks[i].kind.is_list())
            .collect();
        if lists.is_empty() {
            return false;
        }
        let moved: Vec<(BlockKey, BlockKind)> = lists
            .into_iter()
            .filter_map(|i| {
                let b = &self.blocks[i];
                let level = b.kind.level()?.saturating_add_signed(delta);
                let kind = b.kind.with_level(level);
                (kind != b.kind).then_some((b.key, kind))
            })
            .collect();
        if moved.is_empty() {
            return true;
        }
        self.seal();
        self.step(None, |d| {
            for (block, kind) in moved {
                d.run(EditOp::SetKind { block, kind });
            }
        });
        true
    }

    pub fn toggle_todo(&mut self, block: usize) -> bool {
        let Some(BlockKind::Todo { level, checked }) =
            self.blocks.get(block).map(|b| b.kind.clone())
        else {
            return false;
        };
        self.seal();
        self.step(None, |d| {
            let key = d.blocks[block].key;
            d.run(EditOp::SetKind {
                block: key,
                kind: BlockKind::Todo {
                    level,
                    checked: !checked,
                },
            });
        });
        true
    }

    // Why: a divider, page break or image goes after the caret's block, and
    // the caret to a paragraph after it, as the web editor's atoms do.
    pub fn insert_atom(&mut self, kind: BlockKind) -> bool {
        if !kind.is_atom() {
            return false;
        }
        self.seal();
        self.step(None, |d| {
            d.cut_selection();
            let key = d.mint();
            let after = Some(d.insert_point());
            d.run(EditOp::InsertBlock {
                after,
                block: EditBlock::new(key, kind, Vec::new()),
            });
            let at = d
                .resolve(KeyPos {
                    key,
                    cell: 0,
                    offset: 0,
                })
                .block;
            d.open_after(at, BlockKind::Paragraph);
        });
        true
    }
}
