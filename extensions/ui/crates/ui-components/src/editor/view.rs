//! The editor drawn.
//!
//! One vertical scroll whose rows are Rune virtual rows, one per block,
//! built only inside the mounted window. The caret's cell is a Rune text
//! field (caret, typing, marks, input methods); every other block and cell
//! is selectable rich text in one selection group, so a pointer drag selects
//! across blocks. Read-only, no field is drawn.

use std::borrow::Cow;
use std::hash::Hash;
use std::rc::Rc;

use super::keys::{on_key, on_paste};
use super::model::{BlockKey, BlockKind};
use super::peers::{PeerMark, flags, highlights, in_block};
use super::pointer::{press, selected};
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

fn field<S: 'static>(
    t: &'static Tokens,
    s: &BlockEditor,
    (kind, cell): (&BlockKind, usize),
    lens: EditorLens<S>,
    marks: &[(usize, &PeerMark)],
) -> El {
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
    let shown = highlights(t, marks, cell, &s.field.text);
    if !shown.is_empty() {
        input = input.text_highlights(shown);
    }
    if s.doc.blocks().len() == 1 && s.doc.blocks()[0].cells[0].is_empty() {
        input = input.placeholder(words(EditorWords::Empty), t.kit.c.text_faint);
    }
    input
}

// Why: a block's cells side by side (a table row) or its one cell; the
// caret's cell, when it is in this block, is the field.
fn cells<S: 'static>(
    t: &'static Tokens,
    s: &BlockEditor,
    i: usize,
    active: Option<usize>,
    lens: EditorLens<S>,
    marks: &[(usize, &PeerMark)],
) -> El {
    let b = &s.doc.blocks()[i];
    let pieces: Vec<El> = (0..b.cells.len())
        .map(|cell| {
            if active == Some(cell) {
                return col().grow(1.0).min_w(t.layout.space.none).child(field(
                    t,
                    s,
                    (&b.kind, cell),
                    lens,
                    marks,
                ));
            }
            let (id, key) = (s.id.clone(), b.key);
            col()
                .grow(1.0)
                .min_w(t.layout.space.none)
                .child(
                    piece(t, &s.id, b, cell, s.doc.selection_in(i, cell))
                        .text_highlights(highlights(t, marks, cell, &b.cells[cell].text)),
                )
                .on_press_tx(move |_: &mut S, tx| press(&id, key, cell, tx, lens))
        })
        .collect();
    row().w_full().gap(t.layout.space.md).children(pieces)
}

fn body<S: 'static>(
    t: &'static Tokens,
    s: &BlockEditor,
    i: usize,
    number: Option<usize>,
    lens: EditorLens<S>,
    marks: &[(usize, &PeerMark)],
) -> El {
    let b = &s.doc.blocks()[i];
    let active = i == s.doc.caret().block && !s.read_only;
    let field_cell = active.then_some(s.doc.caret().cell);
    let content = if b.kind.is_atom() {
        let mut stack = col().w_full().child(atom(t, s.locale, b));
        if let Some(cell) = field_cell {
            stack = stack.child(field(t, s, (&b.kind, cell), lens, marks));
        }
        stack
    } else {
        cells(t, s, i, field_cell, lens, marks)
    };
    let mut line = row().w_full().gap(t.layout.space.sm).pl(indent(t, &b.kind));
    if let Some(mark) = marker(t, s, i, number, lens) {
        line = line.child(mark);
    }
    col()
        .key(row_key(&s.id, b.key))
        .w_full()
        .py(t.layout.space.xs)
        .children(flags(t, marks))
        .child(line.child(content))
}

fn number(s: &BlockEditor, i: usize) -> Option<usize> {
    match s.doc.blocks()[i].kind {
        BlockKind::Ordered { level } => Some(ordinal(&s.doc, i, level)),
        _ => None,
    }
}

// Why: what a still block's drawing depends on: its content itself, not a
// revision counter, so a block a source hands over again or a document
// reopened under the same editor id never matches what was drawn before;
// the selection over its cells, its list number, the view's settings and
// the token set it was drawn with.
fn version<'a>(
    t: &'static Tokens,
    s: &'a BlockEditor,
    i: usize,
    number: Option<usize>,
    marks: Vec<(usize, &'a PeerMark)>,
) -> impl Hash + 'a {
    let b = &s.doc.blocks()[i];
    let sel: Vec<_> = (0..b.cells.len())
        .map(|c| s.doc.selection_in(i, c))
        .collect();
    let theme = std::ptr::from_ref(t).addr();
    (
        &b.kind,
        &b.cells,
        sel,
        number,
        s.locale,
        s.read_only,
        theme,
        marks,
    )
}

fn block_row<S: 'static>(
    t: &'static Tokens,
    s: &BlockEditor,
    i: usize,
    lens: EditorLens<S>,
    peers: &[PeerMark],
) -> El {
    let number = number(s, i);
    let marks = in_block(peers, s.doc.blocks()[i].key);
    if i == s.doc.caret().block && !s.read_only {
        return body(t, s, i, number, lens, &marks);
    }
    let key = row_key(&s.id, s.doc.blocks()[i].key);
    memo(key, version(t, s, i, number, marks.clone()), || {
        body(t, s, i, number, lens, &marks)
    })
}

// Why: kept for the hosts that have not yet passed their frame's tokens;
// it draws with the Systemprompt brand's light set whatever the window
// shows, so a caller moves to `editor_view_with`.
#[must_use]
pub fn editor_view<S: 'static>(s: &BlockEditor, lens: EditorLens<S>) -> El {
    editor_view_with(
        UiTheme::embedded(Embedded::Systemprompt).tokens(false),
        s,
        lens,
    )
}

#[must_use]
pub fn editor_view_with<S: 'static>(
    t: &'static Tokens,
    s: &BlockEditor,
    lens: EditorLens<S>,
) -> El {
    editor_view_peers(t, s, lens, Vec::new())
}

#[must_use]
pub fn editor_view_peers<S: 'static>(
    t: &'static Tokens,
    s: &BlockEditor,
    lens: EditorLens<S>,
    peers: Vec<PeerMark>,
) -> El {
    let peers: Rc<[PeerMark]> = peers.into();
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
            move |st: &S, i| block_row(t, (lens.read)(st), i, lens, &peers),
        )
        .virtual_rows_version((s.doc.shape, s.read_only, std::ptr::from_ref(t).addr()))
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
