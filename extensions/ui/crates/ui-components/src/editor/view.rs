//! The editor drawn: one vertical scroll whose rows are Rune virtual rows,
//! one per block, built only inside the mounted window. The caret's block is
//! a Rune text field (caret, typing, its own selection, IME); every other
//! block is selectable rich text in one selection group, so a pointer drag
//! selects across blocks and Cmd+C copies it.

use std::borrow::Cow;
use std::ops::Range;

use super::keys::on_key;
use super::model::{Block, Kind, Pos};
use super::state::Editor;
use crate::size_class::SizeClass;
use crate::theme::rune::text::{Span, TextHighlight};
use crate::theme::rune::{
    Cx, El, GrowthSpec, ScrollSpec, SelectionChange, Tx, col, memo, rich, row, text, text_input,
};
use crate::theme::{Embedded, Tokens, UiTheme};
use crate::typography::TextRole;

pub(crate) const FIELD: &str = "ed-field";
pub(crate) const SCROLL: &str = "ed-scroll";
const CELL: char = '\t';

pub(crate) fn row_key(id: u64) -> String {
    format!("b{id}")
}

fn cell_key(id: u64, cell: usize) -> String {
    format!("t{id}-{cell}")
}

pub(crate) fn tokens() -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(false)
}

fn role(kind: Kind) -> TextRole {
    match kind {
        Kind::Heading => TextRole::PageTitle,
        Kind::Paragraph | Kind::Bullet => TextRole::Body,
        Kind::Row => TextRole::Meta,
    }
}

/// One cell of a block's text: its index, where it starts and its words.
#[derive(Clone, Copy)]
struct Cut<'a> {
    cell: usize,
    base: usize,
    part: &'a str,
}

// Why: a text piece of a block, selectable, with the selection's part of it
// highlighted; `base` is where the piece starts in the block's text.
fn piece(t: &Tokens, b: &Block, cut: Cut<'_>, sel: Option<&Range<usize>>) -> El {
    let Cut { cell, base, part } = cut;
    let style = role(b.kind).style(t, SizeClass::Regular);
    let spans: Vec<Span> = b
        .bold
        .iter()
        .filter(|r| r.start >= base && r.end <= base + part.len())
        .map(|r| Span::new(r.start - base, r.end - base).bold())
        .collect();
    let mut el = rich(part.to_owned(), spans)
        .font(style)
        .color(role(b.kind).ink(t))
        .key(cell_key(b.id, cell))
        .selectable(true)
        .wrap()
        .grow(1.0);
    if let Some(r) = sel {
        let start = r.start.clamp(base, base + part.len()) - base;
        let end = r.end.clamp(base, base + part.len()) - base;
        if start < end {
            el = el.text_highlight(TextHighlight::new(start..end, t.kit.selection()));
        }
    }
    el
}

fn still(t: &Tokens, b: &Block, sel: Option<&Range<usize>>) -> El {
    let l = &t.layout;
    let mut base = 0;
    let pieces: Vec<El> = b
        .text
        .split(CELL)
        .enumerate()
        .map(|(cell, part)| {
            let el = piece(t, b, Cut { cell, base, part }, sel);
            base += part.len() + CELL.len_utf8();
            el
        })
        .collect();
    let line = row().w_full().gap(l.space.md).children(pieces);
    match b.kind {
        Kind::Bullet => row()
            .w_full()
            .gap(l.space.sm)
            .pl(l.space.md)
            .child(text("\u{2022}").font(TextRole::Body.style(t, SizeClass::Regular)))
            .child(line),
        _ => line,
    }
}

// Why: a press on a still block puts the caret under the pointer: Rune maps
// the window point to a byte of the piece pressed; a table row's pieces are
// equal columns, so the press's x picks the cell.
fn press(id: u64, cells: usize, tx: &mut Tx) {
    let Some(p) = tx.press_point() else { return };
    let cell = ((p.x / p.w.max(f32::EPSILON)) * cells as f32) as usize;
    let cell = cell.min(cells.saturating_sub(1));
    tx.text_offset_at(
        cell_key(id, cell),
        p.window_x,
        p.window_y,
        move |s: &mut Editor, off, tx| {
            let (Some(off), Some(block)) = (off, s.index_of(id)) else {
                return;
            };
            let base: usize = s.doc.blocks[block]
                .text
                .split(CELL)
                .take(cell)
                .map(|c| c.len() + 1)
                .sum();
            s.pull();
            s.doc.place(
                Pos {
                    block,
                    offset: base + off,
                },
                false,
            );
            s.load();
            tx.focus(FIELD, false);
        },
    );
}

// Why: whether the caret is on the field's first or last visual line decides
// if Up or Down leaves the block; Rune answers from the last layout, after
// the handler, so the answer is kept for the next key.
fn ask_line(s: &Editor, tx: &mut Tx) {
    tx.text_line(FIELD, s.field.focus, |s: &mut Editor, line, _| {
        s.line = line;
    });
}

fn active(t: &Tokens, s: &Editor, b: &Block) -> El {
    let style = role(b.kind).style(t, SizeClass::Regular);
    let field = text_input(&s.field, style)
        .key(FIELD)
        .w_full()
        .color(role(b.kind).ink(t))
        .caret(t.kit.c.text_base, t.kit.selection())
        .on_edit(|s: &mut Editor| &mut s.field)
        .on_input_key(on_key)
        .on_input_change(|s: &mut Editor, _| s.pull())
        .on_input_selection(|s: &mut Editor, tx| {
            s.pull();
            ask_line(s, tx);
        })
        .on_layout_tx(|s: &mut Editor, _, tx| ask_line(s, tx))
        .label("Document");
    col()
        .key(row_key(b.id))
        .w_full()
        .py(t.layout.space.xs)
        .child(field)
}

fn block_row(s: &Editor, i: usize) -> El {
    let t = tokens();
    let b = &s.doc.blocks[i];
    if i == s.doc.caret.block {
        return active(t, s, b);
    }
    let sel = s.doc.selection_in(i);
    let (id, cells) = (b.id, b.text.split(CELL).count());
    memo(row_key(id), (b.rev, sel.clone()), || {
        col()
            .w_full()
            .py(t.layout.space.xs)
            .child(still(t, b, sel.as_ref()))
            .on_press_tx(move |_: &mut Editor, tx| press(id, cells, tx))
    })
}

// Why: a pointer selection, read back into the model as an anchor and a
// caret, so the keyboard and an edit continue from it.
fn selected(s: &mut Editor, change: &SelectionChange, tx: &mut Tx) {
    // Why: while the press is still making the selection, the model is left
    // alone: moving the caret mid-drag would turn the block under the
    // pointer into the field and end Rune's drag.
    let Some(sel) = change.selection().filter(|_| !change.dragging()) else {
        return;
    };
    let ends: Vec<Pos> = sel
        .texts()
        .iter()
        .filter(|p| p.is_selected())
        .filter_map(|p| {
            let (id, cell) = p.key()?.strip_prefix('t')?.split_once('-')?;
            let block = s.index_of(id.parse().ok()?)?;
            let cell: usize = cell.parse().ok()?;
            let base: usize = s.doc.blocks[block]
                .text
                .split(CELL)
                .take(cell)
                .map(|c| c.len() + 1)
                .sum();
            let r = p.range();
            Some([
                Pos {
                    block,
                    offset: base + r.start,
                },
                Pos {
                    block,
                    offset: base + r.end,
                },
            ])
        })
        .flatten()
        .collect();
    if let (Some(first), Some(last)) = (ends.iter().min(), ends.iter().max()) {
        s.doc.anchor = *first;
        s.doc.caret = *last;
        s.load();
        tx.focus(FIELD, false);
    }
}

pub(crate) fn view(s: &Editor, _: &mut Cx<Editor>) -> El {
    let t = tokens();
    let rows = col()
        .key("ed-rows")
        .w_full()
        .px(t.layout.space.lg)
        .growth(GrowthSpec::default())
        .virtual_rows(
            s.doc.blocks.len(),
            t.layout.row,
            |s: &Editor, i| Cow::Owned(row_key(s.doc.blocks[i].id)),
            block_row,
        )
        .virtual_rows_version(s.doc.shape)
        .selection_group(true)
        .on_selection_change(|s: &mut Editor, change: &SelectionChange, tx| {
            selected(s, change, tx);
        });
    col()
        .key(SCROLL)
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(rows)
}
