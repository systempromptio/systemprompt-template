//! The editor drawn.
//!
//! One vertical scroll whose rows are Rune virtual rows, one per block,
//! built only inside the mounted window. The caret's cell is a Rune text
//! field (caret, typing, marks, input methods); every other block and cell
//! is selectable rich text in one selection group, so a pointer drag selects
//! across blocks. Read-only, no field is drawn.

use std::borrow::Cow;

use super::keys::{on_key, on_paste};
use super::model::{BlockKey, BlockKind, DocPos};
use super::state::BlockEditor;
use super::still::{atom, indent, marker, ordinal, piece};
use super::strings::EditorWords;
use crate::locale::Catalogue;
use crate::size_class::SizeClass;
use crate::theme::rune::{
    El, GrowthSpec, ScrollSpec, SelectionChange, Tx, col, memo, row, text_input,
};
use crate::theme::{Embedded, Tokens, UiTheme};
use crate::typography::TextRole;

/// How a view reaches its editor in the caller's state.
pub struct EditorLens<S> {
    pub read: fn(&S) -> &BlockEditor,
    pub write: fn(&mut S) -> &mut BlockEditor,
}

impl<S> Clone for EditorLens<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for EditorLens<S> {}

crate::opaque_debug!(EditorLens<S>; S);

pub(crate) fn row_key(id: &str, key: BlockKey) -> String {
    format!("{id}-b{}", key.0)
}

pub(crate) fn cell_key(id: &str, key: BlockKey, cell: usize) -> String {
    format!("{id}-t{}-{cell}", key.0)
}

pub(crate) fn scroll_key(id: &str) -> String {
    format!("{id}-scroll")
}

pub(crate) fn tokens() -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(false)
}

pub(crate) const fn role(kind: &BlockKind) -> TextRole {
    match kind {
        BlockKind::Heading { level: 1 } => TextRole::PageTitle,
        BlockKind::Heading { level: 2 } => TextRole::SectionTitle,
        BlockKind::Heading { .. } => TextRole::ItemTitle,
        BlockKind::Code { .. } => TextRole::Mono,
        BlockKind::Row { header: true, .. } => TextRole::BodyStrong,
        BlockKind::Image { .. } | BlockKind::Opaque { .. } | BlockKind::PageBreak => {
            TextRole::Caption
        },
        _ => TextRole::Body,
    }
}

// Why: a press on a still cell puts the caret under the pointer: Rune maps
// the window point to a byte of the cell pressed.
fn press<S: 'static>(id: &str, key: BlockKey, cell: usize, tx: &mut Tx, lens: EditorLens<S>) {
    let Some(p) = tx.press_point() else { return };
    tx.text_offset_at(
        cell_key(id, key, cell),
        p.window_x,
        p.window_y,
        move |st: &mut S, off, tx| {
            let s = (lens.write)(st);
            let Some(block) = s.doc.index_of(key) else {
                return;
            };
            s.pull();
            s.doc.seal();
            s.doc.place(
                DocPos {
                    block,
                    cell,
                    offset: off.unwrap_or(0),
                },
                false,
            );
            s.load();
            tx.focus(s.field_key(), false);
        },
    );
}

// Why: whether the caret is on the field's first or last visual line decides
// if Up or Down leaves the block; Rune answers from the last layout, after
// the handler, so the answer is kept for the next key.
fn ask_line<S: 'static>(s: &BlockEditor, tx: &mut Tx, lens: EditorLens<S>) {
    tx.text_line(s.field_key(), s.field.focus, move |st: &mut S, line, _| {
        (lens.write)(st).line = line;
    });
}

fn lend<S: 'static>(
    lens: EditorLens<S>,
) -> impl for<'a> Fn(&'a mut S) -> &'a mut crate::theme::rune::TextEdit + 'static {
    move |st| &mut (lens.write)(st).field
}

fn field<S: 'static>(s: &BlockEditor, kind: &BlockKind, lens: EditorLens<S>) -> El {
    let t = tokens();
    let r = role(kind);
    let words = |w: EditorWords| w.text(s.locale).to_owned();
    let mut input = text_input(&s.field, r.style(t, SizeClass::Regular))
        .key(s.field_key())
        .w_full()
        .color(r.ink(t))
        .caret(t.kit.c.text_base, t.kit.selection())
        .on_edit(lend(lens))
        .on_input_key(move |st: &mut S, ev, tx| on_key((lens.write)(st), ev, tx))
        .on_input_paste(move |st: &mut S, content, tx| on_paste((lens.write)(st), content, tx))
        .on_input_change(move |st: &mut S, _| (lens.write)(st).pull())
        .on_input_selection(move |st: &mut S, tx| {
            let s = (lens.write)(st);
            s.pull();
            ask_line(s, tx, lens);
        })
        .on_layout_tx(move |st: &mut S, _, tx| ask_line((lens.write)(st), tx, lens))
        .label(words(EditorWords::Document));
    if s.doc.blocks().len() == 1 && s.doc.blocks()[0].cells[0].is_empty() {
        input = input.placeholder(words(EditorWords::Empty), t.kit.c.text_faint);
    }
    input
}

// Why: a block's cells side by side (a table row) or its one cell; the
// caret's cell, when it is in this block, is the field.
fn cells<S: 'static>(s: &BlockEditor, i: usize, active: Option<usize>, lens: EditorLens<S>) -> El {
    let t = tokens();
    let b = &s.doc.blocks()[i];
    let pieces: Vec<El> = (0..b.cells.len())
        .map(|cell| {
            if active == Some(cell) {
                return col()
                    .grow(1.0)
                    .min_w(t.layout.space.none)
                    .child(field(s, &b.kind, lens));
            }
            let (id, key) = (s.id.clone(), b.key);
            col()
                .grow(1.0)
                .min_w(t.layout.space.none)
                .child(piece(&s.id, b, cell, s.doc.selection_in(i, cell)))
                .on_press_tx(move |_: &mut S, tx| press(&id, key, cell, tx, lens))
        })
        .collect();
    row().w_full().gap(t.layout.space.md).children(pieces)
}

fn body<S: 'static>(s: &BlockEditor, i: usize, active: bool, lens: EditorLens<S>) -> El {
    let t = tokens();
    let b = &s.doc.blocks()[i];
    let field_cell = (active && !s.read_only).then_some(s.doc.caret().cell);
    let content = if b.kind.is_atom() {
        let mut stack = col().w_full().child(atom(s.locale, b));
        if field_cell.is_some() {
            stack = stack.child(field(s, &b.kind, lens));
        }
        stack
    } else {
        cells(s, i, field_cell, lens)
    };
    let mut line = row().w_full().gap(t.layout.space.sm).pl(indent(&b.kind));
    if let Some(mark) = marker(s, i, lens) {
        line = line.child(mark);
    }
    col()
        .key(row_key(&s.id, b.key))
        .w_full()
        .py(t.layout.space.xs)
        .child(line.child(content))
}

// Why: what a still block's drawing depends on beyond its revision: the
// selection over its cells, its list number and the view's settings.
type Version = (
    u64,
    Vec<Option<std::ops::Range<usize>>>,
    Option<usize>,
    crate::locale::Locale,
    bool,
);

fn version(s: &BlockEditor, i: usize) -> Version {
    let b = &s.doc.blocks()[i];
    let sel = (0..b.cells.len())
        .map(|c| s.doc.selection_in(i, c))
        .collect();
    let number = match b.kind {
        BlockKind::Ordered { level } => Some(ordinal(&s.doc, i, level)),
        _ => None,
    };
    (b.rev, sel, number, s.locale, s.read_only)
}

fn block_row<S: 'static>(s: &BlockEditor, i: usize, lens: EditorLens<S>) -> El {
    if i == s.doc.caret().block && !s.read_only {
        return body(s, i, true, lens);
    }
    let key = row_key(&s.id, s.doc.blocks()[i].key);
    memo(key, version(s, i), || body(s, i, false, lens))
}

// Why: a pointer selection, read back into the model as an anchor and a
// caret, so the keyboard and an edit continue from it. While the press is
// still making it the model is left alone: moving the caret mid-drag would
// turn the block under the pointer into the field and end Rune's drag.
fn selected(s: &mut BlockEditor, change: &SelectionChange, tx: &mut Tx) {
    let Some(sel) = change.selection().filter(|_| !change.dragging()) else {
        return;
    };
    let prefix = format!("{}-t", s.id);
    let ends: Vec<DocPos> = sel
        .texts()
        .iter()
        .filter(|p| p.is_selected())
        .filter_map(|p| {
            let (key, cell) = p.key()?.strip_prefix(prefix.as_str())?.split_once('-')?;
            let block = s.doc.index_of(BlockKey(key.parse().ok()?))?;
            let cell: usize = cell.parse().ok()?;
            let r = p.range();
            Some([
                DocPos {
                    block,
                    cell,
                    offset: r.start,
                },
                DocPos {
                    block,
                    cell,
                    offset: r.end,
                },
            ])
        })
        .flatten()
        .collect();
    if let (Some(first), Some(last)) = (ends.iter().min(), ends.iter().max()) {
        s.pull();
        s.doc.place(*first, false);
        s.doc.place(*last, true);
        if !s.read_only {
            s.load();
            tx.focus(s.field_key(), false);
        }
    }
}

#[must_use]
pub fn editor_view<S: 'static>(s: &BlockEditor, lens: EditorLens<S>) -> El {
    let t = tokens();
    let rows = col()
        .key(format!("{}-rows", s.id))
        .w_full()
        .px(t.layout.space.lg)
        .growth(GrowthSpec::default())
        .virtual_rows(
            s.doc.blocks().len(),
            t.layout.row,
            move |st: &S, i| {
                let s = (lens.read)(st);
                Cow::Owned(row_key(&s.id, s.doc.blocks()[i].key))
            },
            move |st: &S, i| block_row((lens.read)(st), i, lens),
        )
        .virtual_rows_version((s.doc.shape, s.read_only))
        .selection_group(true)
        .on_selection_change(move |st: &mut S, change: &SelectionChange, tx| {
            selected((lens.write)(st), change, tx);
        });
    col()
        .key(scroll_key(&s.id))
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(rows)
}
