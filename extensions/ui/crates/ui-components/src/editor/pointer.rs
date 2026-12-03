//! The pointer on the editor: a press placing the caret in a still cell,
//! and a pointer selection read back into the model.

use super::model::{BlockKey, DocPos};
use super::state::BlockEditor;
use super::view::{EditorLens, cell_key};
use crate::theme::rune::{SelectionChange, Tx};

// Why: a press on a still cell puts the caret under the pointer: Rune maps
// the window point to a byte of the cell pressed.
pub(super) fn press<S: 'static>(
    id: &str,
    key: BlockKey,
    cell: usize,
    tx: &mut Tx,
    lens: EditorLens<S>,
) {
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

// Why: a pointer selection, read back into the model as an anchor and a
// caret, so the keyboard and an edit continue from it. While the press is
// still making it the model is left alone: moving the caret mid-drag would
// turn the block under the pointer into the field and end Rune's drag.
pub(super) fn selected(s: &mut BlockEditor, change: &SelectionChange, tx: &mut Tx) {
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
        s.load();
        if !s.read_only {
            tx.focus(s.field_key(), false);
        }
    }
}
