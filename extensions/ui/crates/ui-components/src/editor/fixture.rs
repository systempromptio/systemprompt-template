//! A 50-page document to measure against: 1,500 blocks in 50 sections of a
//! heading, 20 paragraphs, 5 list items and 4 table rows, about 25,000 words,
//! from a fixed seed so every run measures the same text.

use std::ops::Range;

use super::model::{Doc, Kind};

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

/// A fixed linear congruential sequence, so the fixture is the same on every
/// machine without a dependency.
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

fn block(seq: &mut Seq, at: usize) -> (Kind, String, Vec<Range<usize>>) {
    match at % SECTION {
        0 => (Kind::Heading, seq.words(5), Vec::new()),
        1..=20 => {
            let count = 14 + seq.next(16);
            let text = seq.words(count);
            let first = text.find(' ').unwrap_or(text.len());
            (Kind::Paragraph, text, vec![run(0, first)])
        },
        21..=25 => (Kind::Bullet, seq.words(8), Vec::new()),
        _ => {
            let cells: Vec<String> = (0..3).map(|_| seq.words(2)).collect();
            (Kind::Row, cells.join("\t"), Vec::new())
        },
    }
}

// Why: a bold run, built as a value so a one-run list reads as a list.
pub(crate) const fn run(start: usize, end: usize) -> Range<usize> {
    Range { start, end }
}

pub(crate) fn fifty_pages() -> Doc {
    let mut seq = Seq(0x5eed);
    Doc::new((0..BLOCKS).map(|i| block(&mut seq, i)).collect())
}

pub(crate) fn words(doc: &Doc) -> usize {
    doc.blocks
        .iter()
        .map(|b| b.text.split_whitespace().count())
        .sum()
}
