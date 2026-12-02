//! The editor's state: the document, and the one Rune text field the caret's
//! block is drawn as while it holds the caret, kept in step with it.

use super::model::{Doc, Pos};
use crate::theme::rune::{TextEdit, TextLine};

/// The document, the caret block's field and what the runtime last said of
/// the caret's visual line.
pub(crate) struct Editor {
    pub(crate) doc: Doc,
    pub(crate) field: TextEdit,
    pub(crate) line: Option<TextLine>,
    loaded: (usize, usize),
}

impl Editor {
    pub(crate) fn new(doc: Doc) -> Self {
        let mut ed = Self {
            doc,
            field: TextEdit::new(""),
            line: None,
            loaded: (0, 0),
        };
        ed.load();
        ed
    }

    // Why: the caret moved to another block (or the model changed under the
    // field), so the field is rebuilt from the model with the part of the
    // selection that falls in its block.
    pub(crate) fn load(&mut self) {
        let block = self.doc.caret.block;
        let focused = self.field.focused;
        self.field = TextEdit::new(self.doc.blocks[block].text.clone());
        self.field.focused = focused;
        let caret = self.doc.caret.offset;
        let anchor = match self.doc.selection_in(block) {
            Some(r) if r.start == caret => r.end,
            Some(r) => r.start,
            None => caret,
        };
        self.field.set_selection(anchor, caret);
        self.loaded = (self.field.anchor, self.field.focus);
        self.line = None;
    }

    // Why: Rune edited the field (typing, IME, its own caret motion), so the
    // model takes its text and caret; a selection that reaches other blocks
    // keeps its anchor until the field's own selection changes.
    pub(crate) fn pull(&mut self) {
        let block = self.doc.caret.block;
        if self.doc.blocks[block].text != self.field.text {
            let blk = &mut self.doc.blocks[block];
            blk.text.clone_from(&self.field.text);
            let len = blk.text.len();
            for r in &mut blk.bold {
                r.end = r.end.min(len);
                r.start = r.start.min(r.end);
            }
            blk.bold.retain(|r| r.start < r.end);
            blk.rev += 1;
        }
        let now = (self.field.anchor, self.field.focus);
        self.doc.caret = Pos {
            block,
            offset: now.1,
        };
        if now != self.loaded {
            if self.doc.anchor.block == block || now.0 == now.1 {
                self.doc.anchor = Pos {
                    block,
                    offset: now.0,
                };
            }
            self.loaded = now;
        }
    }

    pub(crate) fn index_of(&self, id: u64) -> Option<usize> {
        self.doc.blocks.iter().position(|b| b.id == id)
    }
}
