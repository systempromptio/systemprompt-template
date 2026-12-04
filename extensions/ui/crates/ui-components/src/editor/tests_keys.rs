//! The editor's keys and pointer in Rune's headless runtime.
//!
//! The field holding the caret cell's marks, undo and redo keys across
//! blocks, a formatting chord and an input rule typed in the field, Tab
//! through a table and a structured paste, read-only, and double and triple
//! clicks.

use super::fixture::{paragraphs, run};
use super::model::{BlockKind, EditMark, MarkKind};
use super::state::BlockEditor;
use super::tests_input::{
    FIELD, at, cmd, plain, press, rect, rig, settle, shift, small, texts, typing,
};
use crate::theme::rune::clipboard::{MemoryClipboard, memory};
use crate::theme::rune::{Key, Mods, Runtime};

#[test]
fn the_field_holds_the_caret_block_s_marks_and_typing_inside_bold_stays_bold() {
    let mut doc = paragraphs(&["bold rest"]);
    doc.place(at(0, 0), false);
    doc.place(at(0, 4), true);
    doc.toggle_mark(&EditMark::Bold);
    doc.place(at(0, 2), false);
    let mut rt = rig(doc);
    assert!(
        !rt.state.field.marks().is_empty(),
        "the field draws the bold run"
    );
    typing(&mut rt, "XY");
    let cell = &rt.state.doc().blocks()[0].cells[0];
    assert_eq!(cell.text, "boXYld rest");
    assert!(cell.covers(MarkKind::Bold, &run(0, 6)), "{:?}", cell.marks);
}

#[test]
fn undo_and_redo_keys_reach_back_across_blocks() {
    let mut rt = rig(small());
    typing(&mut rt, "a");
    plain(&mut rt, Key::Down);
    typing(&mut rt, "b");
    settle(&mut rt);
    assert_eq!(&texts(&rt)[..2], ["afirst block", "sbecond block"]);
    press(&mut rt, Key::Command('z'), cmd());
    press(&mut rt, Key::Command('z'), cmd());
    settle(&mut rt);
    assert_eq!(&texts(&rt)[..2], ["first block", "second block"]);
    press(
        &mut rt,
        Key::Command('z'),
        Mods {
            shift: true,
            ..cmd()
        },
    );
    settle(&mut rt);
    assert_eq!(texts(&rt)[0], "afirst block");
    assert_eq!(rt.state.field.text, "afirst block");
}

#[test]
fn a_chord_formats_the_selection_and_a_rule_typed_in_the_field_sets_the_kind() {
    let mut rt = rig(small());
    for _ in 0..5 {
        press(&mut rt, Key::Right, shift());
    }
    press(&mut rt, Key::Command('b'), cmd());
    settle(&mut rt);
    assert!(rt.state.doc().blocks()[0].cells[0].covers(MarkKind::Bold, &run(0, 5)));
    plain(&mut rt, Key::Down);
    plain(&mut rt, Key::Home);
    plain(&mut rt, Key::Enter);
    plain(&mut rt, Key::Up);
    typing(&mut rt, "## ");
    settle(&mut rt);
    assert_eq!(
        rt.state.doc().blocks()[1].kind,
        BlockKind::Heading { level: 2 }
    );
    assert_eq!(rt.state.field.text, "");
}

#[test]
fn tab_walks_a_table_s_cells_and_a_paste_lands_the_copied_blocks() {
    let mut rt = rig(small());
    rt.update(|s: &mut BlockEditor, _| {
        s.command(&super::EditCommand::InsertTable { rows: 1, cols: 2 });
    });
    settle(&mut rt);
    typing(&mut rt, "a");
    plain(&mut rt, Key::Tab);
    typing(&mut rt, "b");
    plain(&mut rt, Key::Tab);
    settle(&mut rt);
    assert_eq!(texts(&rt)[1], "a\tb");
    assert_eq!(texts(&rt).len(), 6, "Tab past the last cell adds a row");
    let board: MemoryClipboard = memory();
    rt.use_clipboard(&board);
    press(&mut rt, Key::Command('a'), cmd());
    press(&mut rt, Key::Command('c'), cmd());
    plain(&mut rt, Key::Right);
    rt.paste(board.text().map(|t| t.to_string()).unwrap_or_default());
    settle(&mut rt);
    let after = texts(&rt);
    assert_eq!(after.len(), 11, "{after:?}");
    assert_eq!(
        after[5], "fourth blockfirst block",
        "the first copied block joins the caret's"
    );
    assert_eq!(after[6], "a\tb", "the copied rows paste as rows");
}

#[test]
fn read_only_draws_no_field_and_takes_no_typing() {
    let mut rt = rig(small());
    rt.update(|s: &mut BlockEditor, _| s.set_read_only(true));
    settle(&mut rt);
    assert!(rt.find(FIELD).is_none());
    plain(&mut rt, Key::Text("x".into()));
    assert_eq!(texts(&rt)[0], "first block");
}

fn clicks(rt: &mut Runtime<BlockEditor>, n: usize) {
    let r = rect(rt, FIELD);
    let (x, y) = (r[0] + 8.0, r[1] + r[3] / 2.0);
    rt.pointer_move(x, y);
    for _ in 0..n {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
    }
    rt.frame(0.0);
    settle(rt);
}

#[test]
fn a_double_click_selects_a_word_and_a_triple_click_the_block_and_the_model_takes_them() {
    let mut rt = rig(small());
    clicks(&mut rt, 2);
    // Why: a double click on Windows takes the word with the space after it.
    assert_eq!(rt.state.doc().selected_text().trim_end(), "first");
    let mut rt = rig(small());
    clicks(&mut rt, 3);
    assert_eq!(rt.state.doc().selected_text(), "first block");
}
