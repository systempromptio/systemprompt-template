//! A 50-page document to measure against.
//!
//! 1,500 blocks in 50 sections of a heading, 20 paragraphs, 5 list items and
//! 4 table rows, about 25,000 words, from a fixed seed so every run measures
//! the same text.

use std::ops::Range;

use super::model::{BlockKey, BlockKind, EditBlock, EditDoc, EditMark, Inline, MarkSpan};
use super::source::DocumentSource;

pub(crate) const BLOCKS: usize = 1_500;
const SECTION: usize = 30;

const WORDS: [&str; 32] = [
    "agent",
    "budget",
    "review",
    "policy",
    "gateway",
    "token",
    "tenant",
    "audit",
    "the",
    "of",
    "and",
    "a",
    "to",
    "in",
    "is",
    "for",
    "deployment",
    "governance",
    "provider",
    "secret",
    "request",
    "latency",
    "model",
    "cost",
    "with",
    "that",
    "on",
    "by",
    "every",
    "each",
    "this",
    "from",
];

// Why: a fixed linear congruential sequence, so the fixture is the same on
// every machine without a dependency.
struct Seq(u64);

impl Seq {
    fn next(&mut self, below: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % below as u64) as usize
    }

    fn words(&mut self, count: usize) -> String {
        (0..count)
            .map(|_| WORDS[self.next(WORDS.len())])
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn block(seq: &mut Seq, at: usize) -> EditBlock {
    let key = BlockKey(at as u64);
    let table = BlockKey((at - at % SECTION + 26) as u64 | 1 << 40);
    match at % SECTION {
        0 => EditBlock::new(
            key,
            BlockKind::Heading { level: 1 },
            vec![Inline::plain(seq.words(5))],
        ),
        1..=20 => {
            let count = 14 + seq.next(16);
            let text = seq.words(count);
            let first = text.find(' ').unwrap_or(text.len());
            let inline = Inline {
                text,
                marks: vec![MarkSpan::new(run(0, first), EditMark::Bold)],
            };
            EditBlock::new(key, BlockKind::Paragraph, vec![inline])
        },
        21..=25 => EditBlock::new(
            key,
            BlockKind::Bullet { level: 1 },
            vec![Inline::plain(seq.words(8))],
        ),
        n => {
            let cells = (0..3).map(|_| Inline::plain(seq.words(2))).collect();
            EditBlock::new(
                key,
                BlockKind::Row {
                    table,
                    header: n == 26,
                },
                cells,
            )
        },
    }
}

// Why: a mark's range, built as a value so a one-span list reads as a list.
pub(crate) const fn run(start: usize, end: usize) -> Range<usize> {
    Range { start, end }
}

pub(crate) fn fifty_pages() -> EditDoc {
    let mut seq = Seq(0x5eed);
    EditDoc::new((0..BLOCKS).map(|i| block(&mut seq, i)).collect())
}

pub(crate) fn words(doc: &EditDoc) -> usize {
    doc.blocks()
        .iter()
        .flat_map(|b| b.cells.iter())
        .map(|c| c.text.split_whitespace().count())
        .sum()
}

pub(crate) fn paragraphs(texts: &[&str]) -> EditDoc {
    EditDoc::new(
        texts
            .iter()
            .zip(0u64..)
            .map(|(t, k)| {
                EditBlock::new(BlockKey(k), BlockKind::Paragraph, vec![Inline::plain(*t)])
            })
            .collect(),
    )
}

// Why: a document source held as a list of blocks, as a test's stand-in for
// the collaborative copy: it applies the editor's operations to itself.
pub(crate) struct VecSource(pub(crate) EditDoc);

impl DocumentSource for VecSource {
    fn read_blocks(&self) -> Vec<EditBlock> {
        self.0.blocks().to_vec()
    }

    fn read_block(&self, key: BlockKey) -> Option<EditBlock> {
        self.0.blocks().iter().find(|b| b.key == key).cloned()
    }
}
