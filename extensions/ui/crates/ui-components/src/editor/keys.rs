//! What the caret block's field hands the document before Rune edits it:
//! the keys that cross a block edge (Return, Backspace at a block's start,
//! arrows off its first or last line, Shift with any of them) and the edits
//! and copies of a selection that reaches other blocks.

use super::model::Dir;
use super::state::Editor;
use super::view::{FIELD, row_key};
use crate::theme::rune::{Key, KeyEvent, Tx};

fn crossing(s: &Editor, ev: &KeyEvent) -> Option<Dir> {
    let at = s.doc.blocks.get(s.doc.caret.block)?;
    let offset = s.doc.caret.offset;
    let plain = !ev.mods.cmd && !ev.mods.alt && !ev.mods.ctrl;
    let first = s.line.as_ref().is_none_or(|l| l.prev.is_none());
    let last = s.line.as_ref().is_none_or(|l| l.next.is_none());
    match ev.key {
        Key::Left if plain && offset == 0 => Some(Dir::Left),
        Key::Right if plain && offset == at.text.len() => Some(Dir::Right),
        Key::Up if plain && first => Some(Dir::Up),
        Key::Down if plain && last => Some(Dir::Down),
        _ => None,
    }
}

fn reveal(s: &Editor, tx: &mut Tx) {
    let id = s.doc.blocks[s.doc.caret.block].id;
    tx.scroll_into_view(row_key(id));
    tx.focus(FIELD, false);
}

pub(crate) fn on_key(s: &mut Editor, ev: &KeyEvent, tx: &mut Tx) -> bool {
    s.pull();
    let spans = s.doc.spans_blocks();
    if spans && ev.is_command('c') {
        tx.copy(s.doc.selected_text());
        return true;
    }
    let handled = match &ev.key {
        Key::Enter if !ev.mods.shift => {
            s.doc.enter();
            true
        },
        Key::Backspace | Key::Delete if spans => {
            s.doc.delete_selection();
            true
        },
        Key::Text(typed) if spans && !ev.mods.cmd => {
            s.doc.insert(typed);
            true
        },
        Key::Backspace if s.doc.caret.offset == 0 && !s.doc.has_selection() => {
            s.doc.backspace();
            true
        },
        _ => match crossing(s, ev) {
            Some(dir) => {
                let before = s.doc.caret;
                s.doc.step(dir, ev.mods.shift);
                if dir == Dir::Up || dir == Dir::Down || before.block != s.doc.caret.block {
                    true
                } else {
                    s.load();
                    return false;
                }
            },
            None => false,
        },
    };
    if handled {
        s.load();
        reveal(s, tx);
    }
    handled
}
