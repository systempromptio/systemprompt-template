//! Other people's carets and selections, drawn over the one real block.
//!
//! Each caret is a narrow mark at its place in the block's text and its
//! selection a tinted range, both paint-only highlights on the text the
//! block already draws, with the person's name in a flag above the block in
//! their colour. A block draws once whatever the number of people in it.

use std::ops::Range;

use super::model::BlockKey;
use crate::avatar::Avatar;
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::text::TextHighlight;
use crate::theme::rune::{El, el, row, text};
use crate::typography::TextRole;

/// One other person's caret in a block's cell, with their selection there.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PeerMark {
    pub block: BlockKey,
    pub cell: usize,
    pub caret: usize,
    pub selection: Option<Range<usize>>,
    pub name: String,
    pub tint: String,
}

pub(crate) fn peer_key(n: usize, part: &str) -> String {
    format!("editor-peer-{n}-{part}")
}

pub(crate) fn in_block(peers: &[PeerMark], key: BlockKey) -> Vec<(usize, &PeerMark)> {
    peers
        .iter()
        .enumerate()
        .filter(|(_, p)| p.block == key)
        .collect()
}

// Why: a caret sits between two characters; its mark covers the character
// after it, or the one before it at the end of the text.
fn caret_range(text: &str, at: usize) -> Option<Range<usize>> {
    let at = at.min(text.len());
    let at = (0..=at).rev().find(|i| text.is_char_boundary(*i))?;
    if let Some(c) = text[at..].chars().next() {
        return Some(at..at + c.len_utf8());
    }
    let c = text[..at].chars().next_back()?;
    Some(at - c.len_utf8()..at)
}

pub(crate) fn highlights(
    t: &Tokens,
    marks: &[(usize, &PeerMark)],
    cell: usize,
    shown: &str,
) -> Vec<TextHighlight> {
    let mut out = Vec::new();
    for (n, mark) in marks.iter().filter(|(_, m)| m.cell == cell) {
        let (fill, ink) = (Avatar::tint(t, &mark.tint), Avatar::ink(t, &mark.tint));
        if let Some(range) = mark.selection.clone().filter(|r| r.start < r.end) {
            let end = range.end.min(shown.len());
            out.push(
                TextHighlight::new(range.start.min(end)..end, fill)
                    .color(ink)
                    .key(peer_key(*n, "selection")),
            );
        }
        if let Some(range) = caret_range(shown, mark.caret) {
            out.push(
                TextHighlight::new(range, t.kit.c.bg_base)
                    .ring(fill, t.layout.edge)
                    .pad(t.layout.space.none)
                    .radius(t.layout.space.none)
                    .key(peer_key(*n, "caret")),
            );
        }
    }
    out
}

pub(crate) fn flags(t: &Tokens, marks: &[(usize, &PeerMark)]) -> Option<El> {
    if marks.is_empty() {
        return None;
    }
    let caption = TextRole::Caption.style(t, SizeClass::Regular);
    let each = marks.iter().map(|(n, mark)| {
        el().key(peer_key(*n, "flag"))
            .label(mark.name.clone())
            .fill(Avatar::tint(t, &mark.tint))
            .radius(t.layout.control_radius)
            .px(t.layout.space.xxs)
            .child(
                text(mark.name.clone())
                    .font(caption)
                    .color(Avatar::ink(t, &mark.tint)),
            )
    });
    Some(row().gap(t.layout.space.xxs).center_y().children(each))
}
