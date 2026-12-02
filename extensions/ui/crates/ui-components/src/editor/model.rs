//! The document an editor holds: blocks of text with inline bold runs, and a
//! caret and an anchor as (block, byte offset) pairs, with the edits a
//! keyboard makes on it. Pure: no view and no runtime.

use std::ops::Range;

use super::runs::{floor_char, next_char, prev_char, runs_cut, runs_insert};

/// What a block is drawn as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Heading,
    Paragraph,
    Bullet,
    Row,
}

/// One block: its stable id, kind, text, bold runs (byte ranges) and a
/// revision that moves whenever any of them changes.
#[derive(Debug, Clone)]
pub(crate) struct Block {
    pub(crate) id: u64,
    pub(crate) kind: Kind,
    pub(crate) text: String,
    pub(crate) bold: Vec<Range<usize>>,
    pub(crate) rev: u64,
}

/// A place in the document: a block index and a byte offset on a character
/// boundary of that block's text. Ordered by block, then offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub(crate) struct Pos {
    pub(crate) block: usize,
    pub(crate) offset: usize,
}

/// A direction the caret steps in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dir {
    Left,
    Right,
    Up,
    Down,
}

/// The whole document. `shape` moves when blocks are added or removed, so a
/// virtual list can keep its row keys between commits.
#[derive(Debug, Clone)]
pub(crate) struct Doc {
    pub(crate) blocks: Vec<Block>,
    pub(crate) anchor: Pos,
    pub(crate) caret: Pos,
    pub(crate) shape: u64,
    next_id: u64,
}

impl Doc {
    pub(crate) fn new(blocks: Vec<(Kind, String, Vec<Range<usize>>)>) -> Self {
        let blocks: Vec<Block> = blocks
            .into_iter()
            .zip(0u64..)
            .map(|((kind, text, bold), id)| Block {
                id,
                kind,
                text,
                bold,
                rev: 0,
            })
            .collect();
        let next_id = blocks.len() as u64;
        Self {
            blocks,
            anchor: Pos::default(),
            caret: Pos::default(),
            shape: 0,
            next_id,
        }
    }

    fn touch(&mut self, i: usize) {
        self.blocks[i].rev += 1;
    }

    pub(crate) fn ordered(&self) -> (Pos, Pos) {
        (self.anchor.min(self.caret), self.anchor.max(self.caret))
    }

    pub(crate) fn has_selection(&self) -> bool {
        self.anchor != self.caret
    }

    pub(crate) fn spans_blocks(&self) -> bool {
        self.anchor.block != self.caret.block
    }

    // Why: the part of block `i` the selection covers, for its highlight.
    pub(crate) fn selection_in(&self, i: usize) -> Option<Range<usize>> {
        let (a, b) = self.ordered();
        if !self.has_selection() || i < a.block || i > b.block {
            return None;
        }
        let start = if i == a.block { a.offset } else { 0 };
        let end = if i == b.block {
            b.offset
        } else {
            self.blocks[i].text.len()
        };
        Some(start..end)
    }

    pub(crate) fn selected_text(&self) -> String {
        let (a, b) = self.ordered();
        (a.block..=b.block)
            .filter_map(|i| {
                self.selection_in(i)
                    .map(|r| self.blocks[i].text[r].to_owned())
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub(crate) fn place(&mut self, pos: Pos, extend: bool) {
        let block = pos.block.min(self.blocks.len() - 1);
        let offset = floor_char(&self.blocks[block].text, pos.offset);
        self.caret = Pos { block, offset };
        if !extend {
            self.anchor = self.caret;
        }
    }

    pub(crate) fn delete_selection(&mut self) -> bool {
        if !self.has_selection() {
            return false;
        }
        let (a, b) = self.ordered();
        if a.block == b.block {
            let cut = a.offset..b.offset;
            let blk = &mut self.blocks[a.block];
            blk.text.replace_range(cut.clone(), "");
            runs_cut(&mut blk.bold, &cut);
        } else {
            let tail = self.blocks[b.block].text[b.offset..].to_owned();
            let blk = &mut self.blocks[a.block];
            let end = blk.text.len();
            blk.text.truncate(a.offset);
            runs_cut(&mut blk.bold, &(a.offset..end));
            blk.text.push_str(&tail);
            self.blocks.drain(a.block + 1..=b.block);
            self.shape += 1;
        }
        self.touch(a.block);
        self.place(a, false);
        true
    }

    pub(crate) fn insert(&mut self, s: &str) {
        self.delete_selection();
        let Pos { block, offset } = self.caret;
        let blk = &mut self.blocks[block];
        blk.text.insert_str(offset, s);
        runs_insert(&mut blk.bold, offset, s.len());
        self.touch(block);
        self.place(
            Pos {
                block,
                offset: offset + s.len(),
            },
            false,
        );
    }

    pub(crate) fn enter(&mut self) {
        self.delete_selection();
        let Pos { block, offset } = self.caret;
        let blk = &mut self.blocks[block];
        let tail = blk.text.split_off(offset);
        let mut bold = Vec::new();
        for r in &mut blk.bold {
            if r.end > offset {
                bold.push(r.start.max(offset) - offset..r.end - offset);
                r.end = r.end.min(offset);
            }
        }
        blk.bold.retain(|r| r.start < r.end);
        let kind = if blk.kind == Kind::Heading {
            Kind::Paragraph
        } else {
            blk.kind
        };
        let id = self.next_id;
        self.next_id += 1;
        self.blocks.insert(
            block + 1,
            Block {
                id,
                kind,
                text: tail,
                bold,
                rev: 0,
            },
        );
        self.shape += 1;
        self.touch(block);
        self.place(
            Pos {
                block: block + 1,
                offset: 0,
            },
            false,
        );
    }

    pub(crate) fn backspace(&mut self) {
        if self.delete_selection() {
            return;
        }
        let Pos { block, offset } = self.caret;
        if offset > 0 {
            let at = prev_char(&self.blocks[block].text, offset);
            self.anchor = Pos { block, offset: at };
            self.delete_selection();
        } else if block > 0 {
            let at = Pos {
                block: block - 1,
                offset: self.blocks[block - 1].text.len(),
            };
            self.anchor = at;
            self.delete_selection();
        }
    }

    pub(crate) fn step(&mut self, dir: Dir, extend: bool) {
        let Pos { block, offset } = self.caret;
        let text = &self.blocks[block].text;
        let last = self.blocks.len() - 1;
        let to = match dir {
            Dir::Left if offset > 0 => Pos {
                block,
                offset: prev_char(text, offset),
            },
            Dir::Left | Dir::Up if block > 0 => {
                let len = self.blocks[block - 1].text.len();
                let offset = if dir == Dir::Left {
                    len
                } else {
                    offset.min(len)
                };
                Pos {
                    block: block - 1,
                    offset,
                }
            },
            Dir::Right if offset < text.len() => Pos {
                block,
                offset: next_char(text, offset),
            },
            Dir::Right | Dir::Down if block < last => Pos {
                block: block + 1,
                offset: if dir == Dir::Right { 0 } else { offset },
            },
            _ => self.caret,
        };
        self.place(to, extend);
    }
}
