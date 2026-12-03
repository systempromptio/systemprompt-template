//! The web editor's markdown input rules.
//!
//! Run after each typed character: a line start that names a block kind
//! (`# `, `- `, `1. `, `[] `, `> `, three backticks, `---`), a closing
//! delimiter that marks the words it closes (`**`, `*`, a backtick, `~~`),
//! and an address typed before a space, which becomes a link. Each rule is
//! its own undo step, so Undo right after one gives back the characters
//! typed.

use super::doc::{DocPos, EditDoc};
use super::inline::{EditMark, Inline};
use super::kind::BlockKind;
use super::ops::EditOp;

// Why: the kind a paragraph's typed start asks for, as the web editor's
// textblock rules read it.
pub(crate) fn block_rule(head: &str) -> Option<BlockKind> {
    let hashes = head.len() - head.trim_start_matches('#').len();
    if (1..=6).contains(&hashes) && &head[hashes..] == " " {
        return u8::try_from(hashes)
            .ok()
            .map(|level| BlockKind::Heading { level });
    }
    let digits = head.len() - head.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    match head.trim_start() {
        "- " | "+ " | "* " => Some(BlockKind::Bullet { level: 1 }),
        "> " if head == "> " => Some(BlockKind::Quote),
        "```" if head == "```" => Some(BlockKind::Code { language: None }),
        "---" if head == "---" => Some(BlockKind::Divider),
        "[] " | "[ ] " if !head.starts_with(' ') => Some(BlockKind::Todo {
            level: 1,
            checked: false,
        }),
        "[x] " | "[X] " if !head.starts_with(' ') => Some(BlockKind::Todo {
            level: 1,
            checked: true,
        }),
        _ if digits > 0 && &head[digits..] == ". " => Some(BlockKind::Ordered { level: 1 }),
        _ => None,
    }
}

// Why: a closing delimiter's match: the delimiter's width, where the opening
// one starts and the mark the words between them take.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MarkMatch {
    pub(crate) open: usize,
    pub(crate) width: usize,
    pub(crate) mark: EditMark,
}

fn closed(head: &str, delim: &str, mark: EditMark) -> Option<MarkMatch> {
    let body = head.strip_suffix(delim)?;
    let open = body.rfind(delim)?;
    let inner = &body[open + delim.len()..];
    let bad = delim.chars().next().is_some_and(|c| inner.contains(c));
    (!inner.is_empty() && !bad).then_some(MarkMatch {
        open,
        width: delim.len(),
        mark,
    })
}

pub(crate) fn mark_rule(head: &str) -> Option<MarkMatch> {
    if let Some(m) = closed(head, "**", EditMark::Bold) {
        return Some(m);
    }
    if let Some(m) = closed(head, "~~", EditMark::Strike) {
        return Some(m);
    }
    if let Some(m) = closed(head, "`", EditMark::Code) {
        return Some(m);
    }
    let m = closed(head, "*", EditMark::Italic)?;
    let before = head[..m.open].chars().next_back();
    (before != Some('*') && !head.ends_with("**")).then_some(m)
}

// Why: the address just ended by a space: the word before it, when it
// starts as a web address does, and the link it points at.
pub(crate) fn link_rule(head: &str) -> Option<(std::ops::Range<usize>, String)> {
    let body = head.strip_suffix(char::is_whitespace)?;
    let start = body
        .char_indices()
        .rev()
        .find(|(_, c)| c.is_whitespace())
        .map_or(0, |(i, c)| i + c.len_utf8());
    let word = body[start..].trim_end_matches(['.', ',', ';', ':', ')', '!', '?']);
    let href = if word.starts_with("https://") || word.starts_with("http://") {
        word.to_owned()
    } else if word.starts_with("www.") {
        format!("https://{word}")
    } else {
        return None;
    };
    let host = href.split_once("://").map_or("", |(_, rest)| rest);
    host.contains('.')
        .then_some((start..start + word.len(), href))
}

impl EditDoc {
    // Why: after a typed character, the first rule its line now matches.
    pub(crate) fn apply_rules(&mut self) -> bool {
        if self.has_selection() {
            return false;
        }
        let pos = self.caret;
        let block = &self.blocks[pos.block];
        if block.kind.is_atom() || matches!(block.kind, BlockKind::Code { .. }) {
            return false;
        }
        let head = block.cells[pos.cell].text[..pos.offset].to_owned();
        if block.kind == BlockKind::Paragraph
            && let Some(kind) = block_rule(&head)
        {
            self.kind_rule(pos, kind);
            return true;
        }
        if let Some(m) = mark_rule(&head) {
            self.mark_rule(pos, &m);
            return true;
        }
        let Some((range, href)) = link_rule(&head) else {
            return false;
        };
        if self.cell(pos).covers(super::inline::MarkKind::Link, &range) {
            return false;
        }
        let key = self.blocks[pos.block].key;
        self.step(None, |d| {
            d.run(EditOp::AddMark {
                block: key,
                cell: pos.cell,
                range,
                mark: EditMark::Link(href),
            });
        });
        true
    }

    fn kind_rule(&mut self, pos: DocPos, kind: BlockKind) {
        let key = self.blocks[pos.block].key;
        self.step(None, |d| {
            let removed: Inline = d.cell(pos).slice(0..pos.offset);
            d.run(EditOp::DeleteText {
                block: key,
                cell: 0,
                range: 0..pos.offset,
                removed,
            });
            let atom = kind.is_atom();
            d.run(EditOp::SetKind { block: key, kind });
            d.place(DocPos { offset: 0, ..pos }, false);
            if atom {
                let rest = d.cell(DocPos { offset: 0, ..pos }).clone();
                if !rest.is_empty() {
                    d.run(EditOp::DeleteText {
                        block: key,
                        cell: 0,
                        range: 0..rest.len(),
                        removed: rest.clone(),
                    });
                }
                d.open_after(pos.block, BlockKind::Paragraph);
                if !rest.is_empty() {
                    d.put(rest);
                    let start = DocPos {
                        offset: 0,
                        ..d.caret
                    };
                    d.place(start, false);
                }
            }
        });
    }

    fn mark_rule(&mut self, pos: DocPos, m: &MarkMatch) {
        let key = self.blocks[pos.block].key;
        let cell = pos.cell;
        let close = pos.offset - m.width..pos.offset;
        let open = m.open..m.open + m.width;
        self.step(None, |d| {
            for range in [close, open] {
                let removed = d.cell(pos).slice(range.clone());
                d.run(EditOp::DeleteText {
                    block: key,
                    cell,
                    range,
                    removed,
                });
            }
            let inner = m.open..pos.offset - 2 * m.width;
            d.run(EditOp::AddMark {
                block: key,
                cell,
                range: inner.clone(),
                mark: m.mark.clone(),
            });
            d.place(
                DocPos {
                    offset: inner.end,
                    ..pos
                },
                false,
            );
        });
    }
}
