//! The keys the caret cell's field hands the document first.
//!
//! Undo and redo, Select All, the formatting chords, copy and cut of a
//! selection, Return, Tab, the keys that cross a cell or block edge (and
//! Shift with them), word motion off an edge and the edits of a selection
//! that reaches other cells.

use super::commands::EditCommand;
use super::model::{CaretMove, EditMark, fragment_html};
use super::state::BlockEditor;
use crate::theme::rune::{ClipboardContent, Key, KeyEvent, Tx};

fn crossing(s: &BlockEditor, ev: &KeyEvent) -> Option<CaretMove> {
    let pos = s.doc.caret;
    let len = s.doc.cell(pos).len();
    let m = ev.mods;
    let word = m.alt || (m.ctrl && !m.cmd);
    let first = s.line.as_ref().is_none_or(|l| l.prev.is_none());
    let last = s.line.as_ref().is_none_or(|l| l.next.is_none());
    let spans = s.doc.spans_cells();
    match ev.key {
        Key::Up | Key::Down if m.cmd && !m.alt => Some(if ev.key == Key::Up {
            CaretMove::DocStart
        } else {
            CaretMove::DocEnd
        }),
        Key::Left if word && (pos.offset == 0 || spans) => Some(CaretMove::WordLeft),
        Key::Right if word && (pos.offset == len || spans) => Some(CaretMove::WordRight),
        Key::Left if !m.cmd && !word && (pos.offset == 0 || spans) => Some(CaretMove::Left),
        Key::Right if !m.cmd && !word && (pos.offset == len || spans) => Some(CaretMove::Right),
        Key::Up if !m.cmd && (first || spans) => Some(CaretMove::Up),
        Key::Down if !m.cmd && (last || spans) => Some(CaretMove::Down),
        _ => None,
    }
}

pub(crate) fn reveal(s: &BlockEditor, tx: &mut Tx) {
    let key = s.doc.blocks()[s.doc.caret.block].key;
    tx.scroll_into_view(super::view::row_key(&s.id, key));
    tx.focus(s.field_key(), false);
}

// Why: a chord's mark, when the chord formats; Cmd+E is inline code and
// Cmd+Shift+X strike, as the web editor binds them.
fn format_chord(ev: &KeyEvent) -> Option<EditMark> {
    let shift = ev.mods.shift;
    [
        ('b', EditMark::Bold),
        ('i', EditMark::Italic),
        ('u', EditMark::Underline),
        ('e', EditMark::Code),
    ]
    .into_iter()
    .find(|(c, _)| !shift && ev.is_command(*c))
    .map(|(_, m)| m)
    .or_else(|| (shift && ev.is_command('x')).then_some(EditMark::Strike))
}

fn copy(s: &mut BlockEditor, tx: &mut Tx) {
    if let Some(fragment) = s.doc.fragment() {
        let content =
            ClipboardContent::new(fragment.plain.clone()).with_html(fragment_html(&fragment));
        tx.copy_rich(content);
        s.clip = Some(fragment);
    }
}

fn command(s: &mut BlockEditor, ev: &KeyEvent, tx: &mut Tx) -> Option<bool> {
    let selected = s.doc.has_selection();
    let shift = ev.mods.shift;
    let wanted = if ev.is_command('z') {
        Some(if shift {
            EditCommand::Redo
        } else {
            EditCommand::Undo
        })
    } else if ev.is_command('y') {
        Some(EditCommand::Redo)
    } else if ev.is_command('a') {
        Some(EditCommand::SelectAll)
    } else {
        format_chord(ev)
            .filter(|_| selected)
            .map(EditCommand::ToggleMark)
    };
    if let Some(wanted) = wanted {
        s.command(&wanted);
        return Some(true);
    }
    if selected && (ev.is_command('c') || (ev.is_command('x') && !shift)) {
        copy(s, tx);
        if ev.is_command('x') {
            s.doc.delete_selection();
        }
        return Some(true);
    }
    None
}

fn edit_key(s: &mut BlockEditor, ev: &KeyEvent) -> bool {
    let spans = s.doc.spans_cells();
    let pos = s.doc.caret;
    let at_end = pos.offset == s.doc.cell(pos).len();
    let collapsed = !s.doc.has_selection();
    match &ev.key {
        Key::Enter if !ev.mods.shift => s.doc.enter(),
        Key::Tab => return s.doc.tab(ev.mods.shift),
        Key::Backspace | Key::Delete if spans => {
            s.doc.delete_selection();
        },
        Key::Text(typed) if spans && !ev.mods.cmd => s.doc.type_text(typed),
        Key::Backspace if pos.offset == 0 && collapsed => s.doc.backspace(),
        Key::Delete if at_end && collapsed => s.doc.delete_forward(),
        _ => return false,
    }
    true
}

pub(crate) fn on_key(s: &mut BlockEditor, ev: &KeyEvent, tx: &mut Tx) -> bool {
    s.pull();
    if s.read_only {
        return false;
    }
    let handled = match command(s, ev, tx) {
        Some(done) => done,
        None if edit_key(s, ev) => true,
        None => match crossing(s, ev) {
            Some(how) => {
                s.doc.move_caret(how, ev.mods.shift);
                true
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

pub(crate) fn on_paste(s: &mut BlockEditor, content: &ClipboardContent, tx: &mut Tx) -> bool {
    s.pull();
    if s.read_only {
        return false;
    }
    match s.clip.clone().filter(|f| f.plain == content.text()) {
        Some(fragment) => s.doc.paste_fragment(&fragment),
        None => s.doc.paste_plain(content.text()),
    }
    s.load();
    reveal(s, tx);
    true
}
