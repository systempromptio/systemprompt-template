//! The edits a deck view makes, as typed operations on core's slides
//! document: slides added, copied, moved and removed, shapes placed, framed
//! and removed, and a shape's text changed paragraph by paragraph with the
//! smallest change, so core's block ids stay where they were.

use std::ops::Range;

use systemprompt_identifiers::DocumentNodeId;

use super::geometry::DeckFrame;
use super::model::DeckParagraph;

/// One edit to the deck; the host writes it into the live replica.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SlideOp {
    // Why: `like` is the slide whose layout the new one takes: a deck names
    // its own layouts, so no fixed name is ever asked for.
    InsertSlide {
        at: usize,
        title: String,
        body: String,
        like: Option<DocumentNodeId>,
    },
    DuplicateSlide {
        slide: DocumentNodeId,
    },
    DeleteSlide {
        slide: DocumentNodeId,
    },
    MoveSlide {
        slide: DocumentNodeId,
        to: usize,
    },
    InsertTextBox {
        slide: DocumentNodeId,
        words: String,
    },
    InsertImage {
        slide: DocumentNodeId,
        sha256: String,
        frame: DeckFrame,
    },
    SetFrame {
        shape: DocumentNodeId,
        frame: DeckFrame,
    },
    DeleteShape {
        shape: DocumentNodeId,
    },
    // Why: `range` is in characters of the paragraph as it was; the host
    // deletes it, then inserts `text` at its start.
    ReplaceText {
        block: DocumentNodeId,
        range: Range<usize>,
        text: String,
    },
    // Why: a new paragraph after `after`, in the same shape: the host splits
    // `after` at its end and types `text` into the new block.
    InsertParagraphAfter {
        after: DocumentNodeId,
        text: String,
    },
    DeleteParagraph {
        block: DocumentNodeId,
    },
}

// Why: the one range of `before` that differs from `after`, in characters,
// and what replaces it; none when they are equal.
#[must_use]
pub fn splice(before: &str, after: &str) -> Option<(Range<usize>, String)> {
    if before == after {
        return None;
    }
    let (a, b): (Vec<char>, Vec<char>) = (before.chars().collect(), after.chars().collect());
    let start = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let room = a.len().min(b.len()) - start;
    let end = a
        .iter()
        .rev()
        .zip(b.iter().rev())
        .take(room)
        .take_while(|(x, y)| x == y)
        .count();
    let text: String = b[start..b.len() - end].iter().collect();
    Some((start..a.len() - end, text))
}

// Why: the edits that turn a shape's paragraphs into the lines of `text`:
// the unchanged lines at both ends are kept, lines in the middle are
// rewritten in place, extra lines are added after the last kept one and
// missing ones removed. A shape with no paragraph takes no text.
#[must_use]
pub fn paragraph_ops(old: &[DeckParagraph], text: &str) -> Vec<SlideOp> {
    let new: Vec<&str> = text.split('\n').collect();
    if old.is_empty() {
        return Vec::new();
    }
    let mut p = old
        .iter()
        .zip(&new)
        .take_while(|(o, n)| o.text == **n)
        .count();
    let room = old.len().min(new.len()) - p;
    let mut q = old
        .iter()
        .rev()
        .zip(new.iter().rev())
        .take(room)
        .take_while(|(o, n)| o.text == **n)
        .count();
    if old.len() - p - q == 0 {
        if new.len() - p - q == 0 {
            return Vec::new();
        }
        if p > 0 {
            p -= 1;
        } else {
            q -= 1;
        }
    }
    let was = &old[p..old.len() - q];
    let now = &new[p..new.len() - q];
    let mut ops: Vec<SlideOp> = was
        .iter()
        .zip(now)
        .filter_map(|(o, n)| {
            splice(&o.text, n).map(|(range, text)| SlideOp::ReplaceText {
                block: o.id.clone(),
                range,
                text,
            })
        })
        .collect();
    if let Some(anchor) = was.last().filter(|_| now.len() > was.len()) {
        ops.extend(
            now[was.len()..]
                .iter()
                .rev()
                .map(|n| SlideOp::InsertParagraphAfter {
                    after: anchor.id.clone(),
                    text: (*n).to_owned(),
                }),
        );
    }
    ops.extend(
        was.iter()
            .skip(now.len())
            .map(|o| SlideOp::DeleteParagraph {
                block: o.id.clone(),
            }),
    );
    ops
}
