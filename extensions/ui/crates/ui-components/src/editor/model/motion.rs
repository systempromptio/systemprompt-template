//! Caret motion over the whole document.
//!
//! By character, cell and block, by word, to a block's or the document's
//! ends, and the selections a double click (a word), a triple click (a
//! block) and Select All make.

use super::doc::{DocPos, EditDoc};

/// A way the caret moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CaretMove {
    Left,
    Right,
    Up,
    Down,
    WordLeft,
    WordRight,
    BlockStart,
    BlockEnd,
    DocStart,
    DocEnd,
}

fn wordy(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

// Why: Alt+Right: over any spaces and punctuation, then to the word's end.
pub(crate) fn word_right(s: &str, at: usize) -> usize {
    let rest = &s[at..];
    let mut chars = rest.char_indices().peekable();
    while chars.next_if(|(_, c)| !wordy(*c)).is_some() {}
    while chars.next_if(|(_, c)| wordy(*c)).is_some() {}
    chars.peek().map_or(s.len(), |(i, _)| at + i)
}

pub(crate) fn word_left(s: &str, at: usize) -> usize {
    let head = &s[..at];
    let mut chars = head.char_indices().rev().peekable();
    while chars.next_if(|(_, c)| !wordy(*c)).is_some() {}
    let mut start = chars.peek().map_or(0, |(i, c)| i + c.len_utf8());
    while let Some((i, _)) = chars.next_if(|(_, c)| wordy(*c)) {
        start = i;
    }
    start
}

impl EditDoc {
    fn neighbour(&self, pos: DocPos, forward: bool) -> Option<DocPos> {
        let cells = self.blocks[pos.block].cells.len();
        if forward {
            if pos.cell + 1 < cells {
                return Some(DocPos {
                    cell: pos.cell + 1,
                    offset: 0,
                    ..pos
                });
            }
            (pos.block + 1 < self.blocks.len()).then_some(DocPos {
                block: pos.block + 1,
                cell: 0,
                offset: 0,
            })
        } else if pos.cell > 0 {
            let cell = pos.cell - 1;
            Some(DocPos {
                cell,
                offset: self.cell_len(pos.block, cell),
                ..pos
            })
        } else {
            pos.block.checked_sub(1).map(|b| self.end_of(b))
        }
    }

    fn vertical(&self, pos: DocPos, down: bool) -> DocPos {
        let block = if down {
            (pos.block + 1).min(self.blocks.len() - 1)
        } else {
            pos.block.saturating_sub(1)
        };
        if block == pos.block {
            let edge = if down {
                self.cell_len(pos.block, pos.cell)
            } else {
                0
            };
            return DocPos {
                offset: edge,
                ..pos
            };
        }
        self.clamp(DocPos {
            block,
            cell: pos.cell,
            offset: pos.offset,
        })
    }

    fn moved(&self, pos: DocPos, how: CaretMove) -> DocPos {
        let text = &self.cell(pos).text;
        let len = text.len();
        let next = |p: DocPos, fwd| self.neighbour(p, fwd).unwrap_or(p);
        match how {
            CaretMove::Left if pos.offset > 0 => DocPos {
                offset: crate::editor::runs::prev_char(text, pos.offset),
                ..pos
            },
            CaretMove::Right if pos.offset < len => DocPos {
                offset: crate::editor::runs::next_char(text, pos.offset),
                ..pos
            },
            CaretMove::Left | CaretMove::WordLeft if pos.offset == 0 => next(pos, false),
            CaretMove::Right | CaretMove::WordRight if pos.offset >= len => next(pos, true),
            CaretMove::WordLeft => DocPos {
                offset: word_left(text, pos.offset),
                ..pos
            },
            CaretMove::WordRight => DocPos {
                offset: word_right(text, pos.offset),
                ..pos
            },
            CaretMove::Up => self.vertical(pos, false),
            CaretMove::Down => self.vertical(pos, true),
            CaretMove::BlockStart => DocPos { offset: 0, ..pos },
            CaretMove::BlockEnd => DocPos { offset: len, ..pos },
            CaretMove::DocStart => DocPos::default(),
            CaretMove::DocEnd => self.end_of(self.blocks.len() - 1),
            CaretMove::Left | CaretMove::Right => pos,
        }
    }

    // Why: a plain move with a selection collapses it to the side moved
    // toward, as every text editor does, before moving any further.
    pub fn move_caret(&mut self, how: CaretMove, extend: bool) {
        self.seal();
        if !extend && self.has_selection() && matches!(how, CaretMove::Left | CaretMove::Right) {
            let (a, b) = self.ordered();
            self.place(if how == CaretMove::Left { a } else { b }, false);
            return;
        }
        let to = self.moved(self.caret, how);
        self.place(to, extend);
    }

    pub fn select_all(&mut self) {
        self.seal();
        self.place(DocPos::default(), false);
        let end = self.end_of(self.blocks.len() - 1);
        self.place(end, true);
    }

    pub fn select_word_at(&mut self, pos: DocPos) {
        let pos = self.clamp(pos);
        let text = &self.cell(pos).text;
        let start = word_left(text, word_right(text, pos.offset).min(text.len()));
        let start = if start > pos.offset {
            pos.offset
        } else {
            start
        };
        let end = word_right(text, start);
        self.place(
            DocPos {
                offset: start,
                ..pos
            },
            false,
        );
        self.place(DocPos { offset: end, ..pos }, true);
    }

    pub fn select_block(&mut self, block: usize) {
        let block = block.min(self.blocks.len() - 1);
        self.place(
            DocPos {
                block,
                cell: 0,
                offset: 0,
            },
            false,
        );
        let end = self.end_of(block);
        self.place(end, true);
    }
}
