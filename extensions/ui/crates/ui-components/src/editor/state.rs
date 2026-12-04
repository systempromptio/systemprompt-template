//! The editor's state.
//!
//! The document and the one Rune text field the caret's cell is drawn as
//! (its text and marks, so typing inside bold stays bold and Rune's own
//! input method support works), kept in step with the model.

use super::model::{ClipFragment, EditDoc, EditMark, EditOp, Inline, MarkSpan};
use super::source::DocumentSource;
use crate::locale::Locale;
use crate::theme::rune::edit::Mark;
use crate::theme::rune::{MarkRange, TextEdit, TextLine};

/// The document, the caret cell's field, what the runtime last said of the
/// caret's visual line, the last fragment copied, and the view's settings.
pub struct BlockEditor {
    pub locale: Locale,
    pub(crate) id: String,
    pub(crate) doc: EditDoc,
    pub(crate) field: TextEdit,
    pub(crate) line: Option<TextLine>,
    pub(crate) clip: Option<ClipFragment>,
    pub(crate) read_only: bool,
    loaded: (usize, usize),
    loaded_at: (usize, usize),
}

crate::opaque_debug!(BlockEditor);

pub(crate) fn to_rune(m: &MarkSpan) -> MarkRange {
    let mark = match &m.mark {
        EditMark::Bold => Mark::Bold,
        EditMark::Italic => Mark::Italic,
        EditMark::Underline => Mark::Underline,
        EditMark::Strike => Mark::Strike,
        EditMark::Code => Mark::Code,
        EditMark::Link(href) => Mark::Link(href.clone()),
        EditMark::Mention(id) => Mark::Pill(id.clone()),
    };
    MarkRange::new(m.range.clone(), mark)
}

fn from_rune(m: &MarkRange) -> Option<(std::ops::Range<usize>, EditMark)> {
    let mark = match &m.mark {
        Mark::Bold => EditMark::Bold,
        Mark::Italic => EditMark::Italic,
        Mark::Underline => EditMark::Underline,
        Mark::Strike => EditMark::Strike,
        Mark::Code => EditMark::Code,
        Mark::Link(href) => EditMark::Link(href.clone()),
        Mark::Pill(id) => EditMark::Mention(id.clone()),
        _ => return None,
    };
    Some((m.start..m.end, mark))
}

impl BlockEditor {
    #[must_use]
    pub fn new(id: impl Into<String>, doc: EditDoc, locale: Locale) -> Self {
        let mut ed = Self {
            locale,
            id: id.into(),
            doc,
            field: TextEdit::new(""),
            line: None,
            clip: None,
            read_only: false,
            loaded: (0, 0),
            loaded_at: (0, 0),
        };
        ed.load();
        ed
    }

    #[must_use]
    pub fn open(id: impl Into<String>, source: &impl DocumentSource, locale: Locale) -> Self {
        Self::new(id, EditDoc::new(source.read_blocks()), locale)
    }

    #[must_use]
    pub const fn doc(&self) -> &EditDoc {
        &self.doc
    }

    #[must_use]
    pub const fn is_read_only(&self) -> bool {
        self.read_only
    }

    // Why: the part block `index` is drawn as, which a press elsewhere (an
    // outline's heading, a comment) scrolls into view.
    #[must_use]
    pub fn block_part(&self, index: usize) -> Option<String> {
        self.doc
            .blocks()
            .get(index)
            .map(|b| super::view::row_key(&self.id, b.key))
    }

    // Why: the caret cell's field, which such a press focuses.
    #[must_use]
    pub fn field_part(&self) -> String {
        self.field_key()
    }

    // Why: the caret at the start of block `index`, as a press on its
    // heading in an outline asks.
    pub fn go_to(&mut self, index: usize) {
        if index >= self.doc.blocks().len() {
            return;
        }
        self.pull();
        self.doc.seal();
        self.doc.place(
            super::model::DocPos {
                block: index,
                cell: 0,
                offset: 0,
            },
            false,
        );
        self.load();
    }

    // Why: read-only draws no field, so the field may lag the model; it is
    // rebuilt from the model when editing comes back.
    pub fn set_read_only(&mut self, on: bool) {
        self.pull();
        self.read_only = on;
        if !on {
            self.load();
        }
    }

    // Why: the operations the source must apply, oldest first.
    pub fn take_ops(&mut self) -> Vec<EditOp> {
        self.pull();
        self.doc.take_ops()
    }

    pub(crate) fn field_key(&self) -> String {
        format!("{}-field", self.id)
    }

    // Why: the caret moved to another cell (or the model changed under the
    // field), so the field is rebuilt from the model with its marks and the
    // part of the selection that falls in its cell.
    pub(crate) fn load(&mut self) {
        let pos = self.doc.caret;
        let focused = self.field.focused;
        let cell = self.doc.cell(pos);
        let marks = cell.marks.iter().map(to_rune).collect();
        self.field = TextEdit::from_parts(cell.text.clone(), marks, Vec::new()).allow_blocks([]);
        self.field.focused = focused;
        let anchor = match self.doc.selection_in(pos.block, pos.cell) {
            Some(r) if r.start == pos.offset => r.end,
            Some(r) => r.start,
            None => pos.offset,
        };
        self.field.set_selection(anchor, pos.offset);
        self.loaded = (self.field.anchor, self.field.focus);
        self.loaded_at = (pos.block, pos.cell);
        self.line = None;
    }

    fn field_inline(&self) -> Inline {
        let mut inline = Inline::plain(self.field.text.clone());
        for (range, mark) in self.field.marks().iter().filter_map(from_rune) {
            inline.add_mark(range, mark);
        }
        inline
    }

    // Why: Rune edited the field (typing, input method, its own caret
    // motion), so the model takes its text, marks and caret; a selection
    // that reaches other cells keeps its anchor until the field's own
    // selection changes. Read-only there is no field to take from: the
    // model's selection is the pointer's, and taking the idle field's caret
    // would drag it back.
    pub(crate) fn pull(&mut self) {
        if self.read_only {
            return;
        }
        let (block, cell) = self.loaded_at;
        if block >= self.doc.blocks.len() || cell >= self.doc.blocks[block].cells.len() {
            return;
        }
        if self.doc.blocks[block].kind.is_atom() {
            if !self.field.text.is_empty() {
                let typed = std::mem::take(&mut self.field.text);
                self.doc.type_text(&typed);
                self.load();
            }
            return;
        }
        if self.doc.sync_cell((block, cell), &self.field_inline()) {
            self.load();
            return;
        }
        self.take_selection(block, cell);
    }

    fn take_selection(&mut self, block: usize, cell: usize) {
        let now = (self.field.anchor, self.field.focus);
        let at = |offset| super::model::DocPos {
            block,
            cell,
            offset,
        };
        self.doc.caret = at(now.1);
        if now != self.loaded {
            if (self.doc.anchor.block, self.doc.anchor.cell) == (block, cell) || now.0 == now.1 {
                self.doc.anchor = at(now.0);
            }
            self.loaded = now;
        }
    }
}
