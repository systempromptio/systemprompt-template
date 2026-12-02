//! The caret's field and the model kept in step.
//!
//! What the field's text and marks became after Rune edited them, taken
//! into the model as operations (one cut and one insertion at most, then
//! the marks that differ).

use super::doc::{DocPos, EditDoc};
use super::history::TypedRun;
use super::inline::{Inline, MarkKind, MarkSpan};
use super::ops::EditOp;

const KINDS: [MarkKind; 7] = [
    MarkKind::Bold,
    MarkKind::Italic,
    MarkKind::Underline,
    MarkKind::Strike,
    MarkKind::Code,
    MarkKind::Link,
    MarkKind::Mention,
];

// Why: the one changed stretch between two texts: the common start and end
// kept, both on character boundaries.
pub(crate) fn changed(old: &str, new: &str) -> (usize, usize, usize) {
    let mut start = old
        .bytes()
        .zip(new.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    while !old.is_char_boundary(start) || !new.is_char_boundary(start) {
        start -= 1;
    }
    let room = old.len().min(new.len()) - start;
    let mut tail = old
        .bytes()
        .rev()
        .zip(new.bytes().rev())
        .take(room)
        .take_while(|(a, b)| a == b)
        .count();
    while !old.is_char_boundary(old.len() - tail) || !new.is_char_boundary(new.len() - tail) {
        tail -= 1;
    }
    (start, old.len() - tail, new.len() - tail)
}

fn of_kind(marks: &[MarkSpan], kind: MarkKind) -> Vec<MarkSpan> {
    marks
        .iter()
        .filter(|m| m.mark.kind() == kind)
        .cloned()
        .collect()
}

impl EditDoc {
    // Why: Rune edited the caret's cell; the model takes its text and marks
    // and answers whether an input rule then changed the cell under it.
    pub(crate) fn sync_cell(&mut self, at: (usize, usize), field: &Inline) -> bool {
        let (block, cell) = at;
        let old = &self.blocks[block].cells[cell];
        if old.text == field.text && old.marks == field.marks {
            return false;
        }
        let key = self.blocks[block].key;
        let (start, old_end, new_end) = changed(&old.text, &field.text);
        let typed = &field.text[start..new_end];
        let typing =
            (old_end == start && !typed.is_empty() && !typed.contains('\n')).then(|| TypedRun {
                block: key,
                cell,
                start,
                end: new_end,
                spaced: typed.ends_with(char::is_whitespace),
            });
        if typing.is_none() {
            self.seal();
        }
        self.step(typing, |d| {
            if old_end > start {
                let removed = d.blocks[block].cells[cell].slice(start..old_end);
                d.run(EditOp::DeleteText {
                    block: key,
                    cell,
                    range: start..old_end,
                    removed,
                });
            }
            if new_end > start {
                d.run(EditOp::InsertText {
                    block: key,
                    cell,
                    at: start,
                    text: Inline::plain(typed),
                });
            }
            d.sync_marks(block, cell, &field.marks);
        });
        if typing.is_none() {
            return false;
        }
        self.place(
            DocPos {
                block,
                cell,
                offset: new_end,
            },
            false,
        );
        self.apply_rules()
    }

    fn sync_marks(&mut self, block: usize, cell: usize, want: &[MarkSpan]) {
        let key = self.blocks[block].key;
        let len = self.blocks[block].cells[cell].len();
        for kind in KINDS {
            let have = of_kind(&self.blocks[block].cells[cell].marks, kind);
            let goal = of_kind(want, kind);
            if have == goal {
                continue;
            }
            if !have.is_empty() {
                self.run(EditOp::RemoveMark {
                    block: key,
                    cell,
                    range: 0..len,
                    kind,
                });
            }
            for m in goal {
                self.run(EditOp::AddMark {
                    block: key,
                    cell,
                    range: m.range,
                    mark: m.mark,
                });
            }
        }
    }
}
